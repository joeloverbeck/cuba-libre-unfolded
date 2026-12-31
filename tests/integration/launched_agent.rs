//! unfolded-tabletop#304: a session of the table's own, from its launch through the real tool
//! server and socket to the save. Its model is this test, which reads what a model would.
use crate::agent_table::{AgentTable, Room, send};
use crate::faction_seats::Sitting;
use crate::longest::HANDOFF;
use crate::session::act;
use cuba_libre_unfolded::{
    Faction,
    Faction::{Directorio, Government, M26, Syndicate},
    Start,
    agent_clients::{
        Agents, Asked, Became, Call, Client, Clients, Launch, News, Past, ROOM, Refused, Rooms,
        Seat, Stopped,
    },
    faction_seats::{Host, Player, SeatState},
    save::Session,
};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    os::unix::fs::PermissionsExt,
    os::unix::net::UnixStream,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};
use unfolded_tool_server::{Answer, Protocol, Served};

/// How long the test's computer takes to clear what an earlier table left, and to close a
/// client.
const CLEARING: Duration = Duration::from_millis(300);
const SOON: Duration = Duration::from_secs(10);

/// The clients of a computer that has none: a start hands its launch to the test.
#[derive(Clone, Default)]
struct StandIn {
    launches: Arc<Mutex<Vec<Launch>>>,
    cleared: Arc<Mutex<u32>>,
    /// What was done to which window, in order.
    done: Arc<Mutex<Vec<String>>>,
    /// Held by a test that wants `start` to pause after recording its launch and before
    /// returning to `Agents::work`.
    hold_return: Arc<AtomicBool>,
}

impl StandIn {
    fn notes(&self, what: &str, launch: &Launch) {
        let what = format!("{what} {}", launch.window);
        self.done.lock().unwrap().push(what);
    }
}

impl Clients for StandIn {
    fn clear(&self, _: &Rooms) {
        thread::sleep(CLEARING);
        assert!(
            self.launches.lock().unwrap().is_empty(),
            "a window of its own"
        );
        *self.cleared.lock().unwrap() += 1;
    }
    fn start(&self, launch: &Launch, stopped: Stopped) -> Result<(), Refused> {
        self.notes("start", launch);
        self.launches.lock().unwrap().push(launch.clone());
        while self.hold_return.load(Ordering::SeqCst) && !stopped() {
            thread::sleep(Duration::from_millis(1));
        }
        Ok(())
    }
    /// Its session does nothing until the table has heard from it, or wants it no more.
    fn wake(&self, launch: &Launch, stopped: Stopped) -> Became {
        self.notes("wake", launch);
        while !stopped() {
            thread::sleep(Duration::from_millis(1));
        }
        self.notes("stop waking", launch);
        Became::Called
    }
    /// A real one takes seconds to close.
    fn end(&self, launch: &Launch) {
        thread::sleep(CLEARING);
        self.notes("end", launch);
    }
}

/// A match whose factions are handed to agents, as the window hands them.
struct Evening {
    table: Option<AgentTable>,
    agents: Agents,
    clients: StandIn,
    save: std::path::PathBuf,
    _dir: tempfile::TempDir,
}

impl Evening {
    fn open(session: impl FnOnce(&std::path::Path) -> Session) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let save = dir.path().join("match.json");
        let rooms = Rooms {
            data: dir.path().join("data"),
            save: save.clone(),
        };
        let table = AgentTable::open(&rooms, session(&save));
        let clients = StandIn::default();
        Self {
            table: Some(table),
            agents: Agents::new(rooms, Arc::new(clients.clone())),
            clients,
            save,
            _dir: dir,
        }
    }
    fn table(&self) -> &AgentTable {
        self.table.as_ref().unwrap()
    }
    fn hand_over(&mut self, faction: Faction) -> Launch {
        self.hand_over_to(faction, Client::Codex)
    }
    fn hand_over_to(&mut self, faction: Faction, client: Client) -> Launch {
        let key = self
            .agents
            .start(faction, client, std::time::Instant::now(), || {})
            .unwrap();
        self.table().human({
            let key = key.clone();
            move |host, _| host.launch(faction, &key)
        });
        let until = std::time::Instant::now() + SOON;
        loop {
            let launches = self.clients.launches.lock().unwrap();
            if let Some(launch) = launches.iter().find(|it| it.key == key) {
                return launch.clone();
            }
            drop(launches);
            assert!(std::time::Instant::now() < until, "no client was started");
        }
    }
    /// Have a fresh session of the same client take `faction`'s seat, as the window does.
    fn start_fresh(&mut self, faction: Faction) -> Launch {
        let client = self.agents.client(faction).unwrap();
        let key = self
            .agents
            .start(faction, client, std::time::Instant::now(), || {})
            .unwrap();
        self.table().human({
            let key = key.clone();
            move |host, _| send(host.start_fresh(faction, &key))
        });
        self.until(|| {
            let launches = self.clients.launches.lock().unwrap();
            launches.iter().find(|it| it.key == key).cloned()
        })
    }
    fn until<T>(&self, mut comes: impl FnMut() -> Option<T>) -> T {
        let end = std::time::Instant::now() + SOON;
        loop {
            if let Some(it) = comes() {
                return it;
            }
            assert!(std::time::Instant::now() < end, "it never came");
            thread::sleep(Duration::from_millis(1));
        }
    }
    /// Wait for live agent news, skipping any superseded `given_up` mailbox entries.
    fn news(&mut self) -> Vec<News> {
        let end = std::time::Instant::now() + SOON;
        loop {
            if self.agents.has_news() {
                let got = self.agents.news();
                if !got.is_empty() {
                    return got;
                }
            }
            assert!(std::time::Instant::now() < end, "no agent news arrived");
            thread::sleep(Duration::from_millis(1));
        }
    }
    fn decisions(&self) -> Vec<String> {
        let record: Value = serde_json::from_slice(&std::fs::read(&self.save).unwrap()).unwrap();
        serde_json::from_value(record["payload"]["decisions"].clone()).unwrap()
    }
}

/// A client's process as the table meets it: the request that its window's program keeps
/// open, and its tool server.
struct Running {
    runs: UnixStream,
    to: std::io::PipeWriter,
    from: mpsc::Receiver<Value>,
    asked: u64,
    /// Everything the model could read.
    read: String,
}

impl Running {
    fn of(launch: &Launch, table: &AgentTable) -> Self {
        let mut runs = UnixStream::connect(&launch.socket).unwrap();
        writeln!(runs, "{}", json!({"op": "runs", "key": launch.key})).unwrap();
        // A real client takes far longer to start than the table to read that.
        let faction = launch.faction;
        assert!(table.comes(SOON, move |host, _| host.client_runs(faction)));
        let (input, to) = std::io::pipe().unwrap();
        let (output, answers) = std::io::pipe().unwrap();
        let mut server = launch.server();
        // This session was admitted by no client's launch.
        server.served = Served::ByHand;
        thread::spawn(move || server.serve(input, answers).unwrap());
        let (tell, from) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                let _ = tell.send(serde_json::from_str(&line).unwrap());
            }
        });
        let mut client = Self {
            runs,
            to,
            from,
            asked: 0,
            read: String::new(),
        };
        client.ask(
            "initialize",
            json!({
                "protocolVersion": "2025-11-25", "capabilities": {},
                "clientInfo": {"name": "a test", "version": "1"},
            }),
        );
        client.heard();
        writeln!(
            client.to,
            "{}",
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"})
        )
        .unwrap();
        client
    }
    fn ask(&mut self, method: &str, params: Value) {
        self.asked += 1;
        let request =
            json!({"jsonrpc": "2.0", "id": self.asked, "method": method, "params": params});
        writeln!(self.to, "{request}").unwrap();
    }
    /// Call a tool, and leave the call open.
    fn call(&mut self, tool: &str, arguments: Value) {
        self.ask("tools/call", json!({"name": tool, "arguments": arguments}));
    }
    fn heard(&mut self) -> Value {
        let heard = self.from.recv_timeout(SOON).expect("an answer");
        self.read += &heard.to_string();
        heard
    }
    /// What the open call is answered: whether as an error, and its words.
    fn told(&mut self) -> (bool, String) {
        let result = self.heard()["result"].take();
        let error = result["isError"].as_bool().unwrap_or(false);
        (
            error,
            result["content"][0]["text"].as_str().unwrap().to_owned(),
        )
    }
    fn view(&mut self, tool: &str, arguments: Value) -> Value {
        self.call(tool, arguments);
        let (error, words) = self.told();
        assert!(!error, "{words}");
        serde_json::from_str(&words).unwrap()
    }
    fn silent_for(&self, time: Duration) -> bool {
        self.from.recv_timeout(time).is_err()
    }
    /// Whether nothing has told this client's program to close it.
    fn runs_on(&mut self) -> bool {
        let short = Some(Duration::from_millis(100));
        self.runs.set_read_timeout(short).unwrap();
        self.runs.read(&mut [0; 1]).is_err()
    }
    /// Whether the table, or its end, tells this client's program to close it.
    fn is_to_close(&mut self) -> bool {
        self.runs.set_read_timeout(Some(SOON)).unwrap();
        self.runs.read(&mut [0; 1]).is_ok()
    }
}

/// The ticket's whole course: its brief and a legal choice, the save changed once, a wait for
/// news alone, and Take back while the next move is held.
#[test]
fn a_launched_agent_plays_and_its_faction_is_taken_back_while_its_move_is_held() {
    let mut evening = Evening::open(|save| Session::create_seeded(save, 5).unwrap());
    let launch = evening.hand_over(Directorio);
    let mode =
        |path: &std::path::Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&launch.file()), 0o600);
    assert_eq!(mode(launch.folder.parent().unwrap()), 0o700);
    let state = |evening: &Evening| {
        evening.table().human(|host, room| {
            host.state(Directorio, room.session.game(), std::time::Instant::now())
        })
    };
    assert_eq!(state(&evening), SeatState::Starting);
    let mut client = Running::of(&launch, evening.table());
    assert_eq!(
        state(&evening),
        SeatState::Starting,
        "its tools alone are no arrival"
    );

    let look = client.view("look", json!({}));
    assert_eq!(state(&evening), SeatState::AtTable);
    assert_eq!(look["brief"]["faction"], "Directorio");
    assert_eq!(look["view"]["faction"], "Directorio");
    assert_eq!(look["view"]["decision"]["yours"], false);

    // It is woken by its decision, and by nothing before.
    client.call("wait", json!({}));
    assert!(client.silent_for(Duration::from_millis(300)));
    evening.table().human(|_, room| {
        HANDOFF
            .iter()
            .for_each(|action| drop(act(&mut room.session, action)));
    });
    let woken: Value = serde_json::from_str(&client.told().1).unwrap();
    assert_eq!(woken["status"], "decision");
    assert!(
        woken["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|choice| { choice["id"] == "5:event:shaded" && choice["supported"] == true })
    );

    // One choice changes the save once, and its effect comes back with the next decision.
    let before = evening.decisions();
    let applied = client.view("choose", json!({"revision": 5, "id": "5:event:shaded"}));
    assert_eq!(
        applied["choice"]["status"],
        Value::Null,
        "answered at once: {}",
        applied["status"]
    );
    assert_eq!(
        (&applied["status"], &applied["view"]["revision"]),
        (&json!("applied"), &json!(6))
    );
    assert_eq!(
        evening.decisions(),
        [&before[..], &["event:shaded".to_owned()]].concat()
    );

    // A choice at a revision that is over does nothing. Its answer has the whole view, so it
    // is no error to the client: Claude Code shows its model 10,000 characters of an error.
    let refused = client.view("choose", json!({"revision": 5, "id": "5:event:shaded"}));
    assert_eq!(refused["status"], "refused");
    assert!(
        refused["error"].as_str().unwrap().contains("Stale"),
        "{refused}"
    );
    assert_eq!(refused["view"]["revision"], 6);
    assert!(refused["view"]["state"]["spaces"].is_array());
    let saved = std::fs::read(&evening.save).unwrap();

    // Its next move is held, and the human takes the faction back.
    evening.table().human(|_, room| room.settled = false);
    client.call("choose", json!({"revision": 6, "id": "6:resolve-shaded"}));
    assert!(
        evening
            .table()
            .comes(SOON, |host, _| host.holds_choice(Directorio))
    );
    evening.agents.give_up(Directorio);
    evening
        .table()
        .human(|host, _| send(host.take_back(Directorio)));
    assert!(client.is_to_close());
    evening.table().human(|_, room| room.settled = true);
    assert!(
        client.silent_for(Duration::from_millis(300)),
        "no turn of its model's"
    );
    assert_eq!(
        std::fs::read(&evening.save).unwrap(),
        saved,
        "the held move was applied"
    );

    // A late call is refused, and the human acts.
    client.call("look", json!({}));
    let (error, words) = client.told();
    assert!(
        error && words.contains("The human plays Directorio now"),
        "{words}"
    );
    evening.table().human(|host, room| {
        assert_eq!(host.player(Directorio), Player::Human);
        act(&mut room.session, "resolve-shaded");
    });
    assert_eq!(evening.table().human(|_, room| room.commits.len()), 1);

    // Nothing it could read names what is the table's.
    let socket = launch.socket.display().to_string();
    for private in [
        launch.key.as_str(),
        socket.as_str(),
        "\"player\"",
        "\"mode\"",
    ] {
        assert!(
            !client.read.contains(&private.replace('"', "\\\"")),
            "{private}"
        );
    }
}

/// unfolded-tabletop#305: 26July, Directorio and Syndicate are played by agents of both
/// client families, and the human plays Government.
struct Opponents {
    evening: Evening,
    m26: Running,
    directorio: Running,
    syndicate: Running,
}

impl Opponents {
    fn seated() -> Self {
        let mut evening = Evening::open(|save| Session::create_seeded(save, 5).unwrap());
        let launches = [
            (M26, Client::ClaudeCode),
            (Directorio, Client::Codex),
            (Syndicate, Client::ClaudeCode),
        ]
        .map(|(faction, client)| evening.hand_over_to(faction, client));
        for (one, other) in [(0, 1), (0, 2), (1, 2)] {
            assert_ne!(launches[one].folder, launches[other].folder);
            assert_ne!(launches[one].key, launches[other].key);
        }
        let mut running = launches.each_ref().map(|launch| {
            let mut client = Running::of(launch, evening.table());
            let look = client.view("look", json!({}));
            for told in [&look["brief"], &look["view"]] {
                assert_eq!(told["faction"], json!(launch.faction));
            }
            client
        });
        let [m26, directorio, syndicate] = &mut running;
        // Nothing is asked of these two yet.
        for idle in [directorio, syndicate] {
            idle.call("wait", json!({}));
        }
        assert!(m26.runs_on());
        let [m26, directorio, syndicate] = running;
        Self {
            evening,
            m26,
            directorio,
            syndicate,
        }
    }
    fn table(&self) -> &AgentTable {
        self.evening.table()
    }
    fn revision(&self) -> u64 {
        self.table()
            .human(|_, room| room.session.observe().revision)
    }
    fn resources(&self) -> [u8; 4] {
        self.table()
            .human(|_, room| room.session.observe().resources)
    }
    fn saved(&self) -> Vec<u8> {
        std::fs::read(&self.evening.save).unwrap()
    }
    fn waits(&self, faction: Faction) -> bool {
        self.table().comes(SOON, move |host, _| host.waits(faction))
    }
    /// The arguments that choose `action` as the match stands.
    fn choice(&self, action: &str) -> Value {
        let revision = self.revision();
        json!({"revision": revision, "id": format!("{revision}:{action}")})
    }
}

/// A Transfer between two agents at one table (R 1.5.1): the one that asks cannot grant it,
/// nor can the third or anybody who only knows a faction's name, and the giver's own choice
/// moves the Resources. Nobody else is woken.
#[test]
fn of_three_agents_only_the_giver_grants_a_transfer() {
    let mut s = Opponents::seated();
    assert_eq!(s.resources(), [6, 0, 5, 15]);
    for action in ["terror", "transfer"] {
        let choice = s.choice(action);
        assert_eq!(s.m26.view("choose", choice)["status"], "applied");
    }
    let ask = s.choice("ask:3:2");
    s.m26.call("choose", ask);
    let asked: Value = serde_json::from_str(&s.syndicate.told().1).unwrap();
    assert_eq!(asked["status"], "decision");
    assert!(s.waits(M26) && s.waits(Directorio));

    let (saved, grant) = (s.saved(), s.choice("authorize:2"));
    for session in [&mut s.m26, &mut s.directorio] {
        let refused = session.view("choose", grant.clone());
        assert_eq!(refused["status"], "refused", "{refused}");
        assert_eq!(refused["view"]["decision"]["yours"], false);
    }
    assert_eq!(s.saved(), saved);
    assert!(s.waits(M26) && s.waits(Directorio), "their waits go on");
    // Neither does a stranger get in, by a faction's name, a made-up key or a seat's name.
    let socket = s.evening.agents.rooms().socket();
    for request in [
        json!({"op": "join", "faction": "Syndicate"}),
        json!({"op": "join", "faction": "Government"}),
        json!({"op": "sit", "key": "0123456789abcdef"}),
        json!({"op": "choose", "player": "syndicate", "revision": 3, "id": "3:authorize:2"}),
    ] {
        let mut stranger = UnixStream::connect(&socket).unwrap();
        writeln!(stranger, "{request}").unwrap();
        let mut answer = String::new();
        BufReader::new(stranger).read_line(&mut answer).unwrap();
        assert!(answer.contains("\"refused\""), "{request}: {answer}");
    }
    assert_eq!(s.saved(), saved);

    let granted = s.choice("authorize:2");
    s.syndicate.call("choose", granted);
    assert!(s.table().comes(SOON, |_, room| room.commits.len() == 4));
    assert_eq!(s.resources(), [6, 2, 5, 13]);
}

/// A proclamation is told under its author's name and is there for every other player, at
/// the position as it was. It wakes nobody. The human alone turns the card.
#[test]
fn a_proclamation_reaches_the_other_agents_without_waking_them() {
    let mut s = Opponents::seated();
    let position = |s: &Opponents| s.table().human(|_, room| room.session.game().clone());
    let before = position(&s);
    let words = "Peasants of Oriente: the Sierra is with you.";
    let said = json!({"revision": 0, "card": 17, "text": words});
    let published = s.m26.view("publish", said);
    assert_eq!(published["status"], "published", "{published}");
    assert_eq!(position(&s), before);
    for idle in [&s.directorio, &s.syndicate] {
        assert!(
            idle.silent_for(Duration::from_millis(300)),
            "woken by words"
        );
    }
    for other in [&mut s.directorio, &mut s.syndicate] {
        let heard = &other.view("look", json!({}))["view"]["proclamations"]["published"];
        assert_eq!(heard.as_array().unwrap().len(), 1);
        assert_eq!(
            (&heard[0]["author"], &heard[0]["text"]),
            (&json!("M26"), &json!(words))
        );
    }

    // All pass, Government too, and the card is left to the human.
    let mut decides = position(&s).observe().owner;
    for _ in 0..4 {
        let pass = match decides {
            M26 => "pass",
            Directorio => "directorio:pass",
            Syndicate => "syndicate:pass",
            Government => "government:pass",
        };
        let choice = s.choice(pass);
        let revision = s.revision();
        match decides {
            M26 => s.m26.call("choose", choice),
            Directorio => s.directorio.call("choose", choice),
            Syndicate => s.syndicate.call("choose", choice),
            Government => s
                .table()
                .human(move |_, room| drop(act(&mut room.session, pass))),
        }
        assert!(s.table().comes(SOON, move |_, room| {
            room.session.observe().revision > revision
        }));
        decides = position(&s).observe().owner;
    }
    let turn = s.table().human(|_, room| {
        let choices = room.session.observe().choices;
        let turn = choices
            .into_iter()
            .find(|it| it.action().starts_with("advance"));
        turn.expect("the card is over").id
    });
    let (saved, revision) = (s.saved(), s.revision());
    let refused = s
        .m26
        .view("choose", json!({"revision": revision, "id": turn}));
    assert_eq!(refused["status"], "refused");
    let why = refused["error"].as_str().unwrap();
    assert!(why.contains("The human turns the card"), "{why}");
    assert_eq!(s.saved(), saved);
}

/// One agent is taken back while the others wait or decide: they keep their seats, their
/// decisions and their clients. The table's end closes those, and no other table's.
#[test]
fn taking_one_agent_back_leaves_the_others_and_the_end_closes_only_this_tables() {
    let mut elsewhere = Evening::open(|save| Session::create_seeded(save, 5).unwrap());
    let other = elsewhere.hand_over(Directorio);
    let mut other = Running::of(&other, elsewhere.table());
    other.view("look", json!({}));
    other.call("wait", json!({}));

    let mut s = Opponents::seated();
    s.evening.agents.give_up(Syndicate);
    s.table().human(|host, _| send(host.take_back(Syndicate)));
    assert!(s.syndicate.is_to_close());
    assert!(s.m26.runs_on() && s.directorio.runs_on());
    let players = s.table().human(|host, _| host.players());
    let (human, agent) = (Player::Human, Player::Agent);
    assert_eq!(players, [human, agent, agent, human]);
    // 26July's decision is as open as it was, and Directorio is woken by its own.
    for action in HANDOFF {
        let choice = s.choice(action);
        let commits = s.table().human(|_, room| room.commits.len());
        s.m26.call("choose", choice);
        assert!(
            s.table()
                .comes(SOON, move |_, room| room.commits.len() > commits)
        );
        if action != "terror:finish" {
            assert!(s.m26.told().1.contains("applied"), "{action}");
        }
    }
    let woken: Value = serde_json::from_str(&s.directorio.told().1).unwrap();
    assert_eq!(woken["status"], "decision");
    assert_eq!(woken["view"]["revision"], 5);

    drop(s.evening.table.take());
    assert!(s.m26.is_to_close() && s.directorio.is_to_close());
    assert!(other.runs_on() && other.silent_for(Duration::from_millis(300)));
    assert!(elsewhere.table().human(|host, _| host.waits(Directorio)));
}

/// The game is lost without a word: the client's program hears it, and so does its session.
/// The save opens with what was committed and every faction the human's.
#[test]
fn a_lost_table_closes_the_client_and_keeps_the_save() {
    let mut evening = Evening::open(|save| {
        let mut session = Session::create_seeded(save, 5).unwrap();
        HANDOFF
            .iter()
            .for_each(|action| drop(act(&mut session, action)));
        session
    });
    let launch = evening.hand_over(Directorio);
    let mut client = Running::of(&launch, evening.table());
    client.view("look", json!({}));
    client.view("choose", json!({"revision": 5, "id": "5:event:shaded"}));
    let mut table = evening.table.take().unwrap();
    table.orderly = false;
    drop(table);
    assert!(client.is_to_close());
    client.call("look", json!({}));
    let (error, words) = client.told();
    assert!(error && words.contains("End your turn"), "{words}");

    let rooms = evening.agents.rooms().clone();
    let again = AgentTable::open(&rooms, Session::open(&evening.save, None).unwrap());
    let (players, revision) =
        again.human(|host, room| (host.players(), room.session.observe().revision));
    assert_eq!((players, revision), ([Player::Human; 4], 6));
    let mut late = UnixStream::connect(&launch.socket).unwrap();
    writeln!(late, "{}", json!({"op": "runs", "key": launch.key})).unwrap();
    let mut answer = String::new();
    BufReader::new(late).read_line(&mut answer).unwrap();
    assert!(
        answer.contains("closed"),
        "a client that starts late: {answer}"
    );
}

/// Each start is told of once, a given-up one never, and what an earlier table left is
/// cleared before the first alone.
#[test]
fn what_became_of_a_start_is_news_unless_it_was_given_up() {
    let mut evening = Evening::open(|save| Session::create_seeded(save, 5).unwrap());
    // The window's thread waits for none of it, and no client starts before it is done.
    let asked = std::time::Instant::now();
    for faction in [Directorio, Syndicate] {
        evening
            .agents
            .start(faction, Client::Codex, std::time::Instant::now(), || {})
            .unwrap();
        evening.agents.give_up(faction);
    }
    assert!(asked.elapsed() < CLEARING / 2, "{:?}", asked.elapsed());
    let first = evening.hand_over(Directorio);
    let second = evening.hand_over(Directorio);
    assert_ne!(first.key, second.key);
    assert_ne!(first.folder, second.folder);
    evening.hand_over(Syndicate);
    let mut news = Vec::new();
    let until = std::time::Instant::now() + SOON;
    while news.len() < 2 && std::time::Instant::now() < until {
        news.extend(evening.agents.news());
    }
    let mut of: Vec<Faction> = news.iter().map(|it| it.faction).collect();
    of.sort_by_key(|it| it.index());
    assert_eq!(of, [Directorio, Syndicate], "{news:?}");
    assert!(news.iter().all(|it| it.became == Became::Called));
    assert_eq!(*evening.clients.cleared.lock().unwrap(), 1);
}

// --- Recovery (unfolded-tabletop#306) ---------------------------------------------------

impl Running {
    /// The client cuts its open call off, as an interrupted turn does.
    fn interrupts(&mut self) {
        let asked = self.asked;
        let cancelled = json!({
            "jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": asked},
        });
        writeln!(self.to, "{cancelled}").unwrap();
    }
    fn look(&mut self) -> Value {
        self.view("look", json!({}))
    }
}

fn at_the_handoff(save: &std::path::Path) -> Session {
    let mut session = Session::create_seeded(save, 5).unwrap();
    for action in HANDOFF {
        act(&mut session, action);
    }
    session
}

/// A call that is cut off loses nothing: the decision that came meanwhile is there, and so is
/// the word of a move that was not made. Each is told where the session next asks.
#[test]
fn an_interrupted_call_loses_no_decision_and_no_release() {
    let mut evening = Evening::open(|save| Session::create_seeded(save, 5).unwrap());
    let launch = evening.hand_over(Directorio);
    let mut client = Running::of(&launch, evening.table());
    client.look();
    client.call("wait", json!({}));
    assert!(
        evening
            .table()
            .comes(SOON, |host, _| host.waits(Directorio))
    );
    client.interrupts();
    assert!(
        evening
            .table()
            .comes(SOON, |host, _| !host.waits(Directorio))
    );
    evening.table().human(|_, room| {
        HANDOFF
            .iter()
            .for_each(|action| drop(act(&mut room.session, action)));
    });
    let woken = client.view("wait", json!({}));
    assert_eq!(woken["status"], "decision");
    assert_eq!(woken["view"]["revision"], 5);

    // Its move is held as its call is cut off, and the match passes that move by.
    evening.table().human(|_, room| room.settled = false);
    let pass = json!({"revision": 5, "id": "5:directorio:pass"});
    client.call("choose", pass.clone());
    assert!(
        evening
            .table()
            .comes(SOON, |host, _| host.holds_choice(Directorio))
    );
    client.interrupts();
    assert!(
        evening
            .table()
            .comes(SOON, |host, _| !host.waits(Directorio))
    );
    evening.table().human(|_, room| {
        act(&mut room.session, "event:shaded");
        room.settled = true;
    });
    let look = client.look();
    assert_eq!(look["released"][0]["id"], pass["id"], "{look}");
    assert_eq!(look["view"]["revision"], 6);
    assert_eq!(client.look()["released"], Value::Null, "told once");
    assert_eq!(evening.table().human(|_, room| room.commits.len()), 0);
}

/// The client is lost at its decision, a fresh session of the same client takes the seat, and
/// the decision takes effect once. Nothing of the first launch comes back, late or not.
#[test]
fn a_fresh_session_plays_the_decision_that_a_lost_one_left() {
    let mut evening = Evening::open(at_the_handoff);
    let before = evening.decisions();
    let lost = evening.hand_over_to(Directorio, Client::ClaudeCode);
    let mut old = Running::of(&lost, evening.table());
    old.look();
    old.runs.shutdown(std::net::Shutdown::Both).unwrap();
    let state = |evening: &Evening| {
        evening.table().human(|host, room| {
            host.state(Directorio, room.session.game(), std::time::Instant::now())
        })
    };
    evening.until(|| (state(&evening) == SeatState::Gone).then_some(()));
    assert_eq!(evening.decisions(), before);

    let fresh = evening.start_fresh(Directorio);
    assert_eq!(fresh.client, Client::ClaudeCode);
    assert_ne!((&fresh.key, &fresh.folder), (&lost.key, &lost.folder));
    let mut new = Running::of(&fresh, evening.table());
    // The tool server that the lost client left joins again by itself, and is refused.
    old.call("choose", json!({"revision": 5, "id": "5:directorio:pass"}));
    let (error, words) = old.told();
    assert!(error && words.contains("End your turn"), "{words}");
    assert_eq!(evening.decisions(), before);

    let look = new.look();
    assert_eq!(look["brief"]["faction"], "Directorio");
    assert_eq!(look["view"]["decision"]["yours"], true);
    let made = json!({"revision": 5, "id": "5:event:shaded"});
    assert_eq!(new.view("choose", made)["status"], "applied");
    old.call("choose", json!({"revision": 6, "id": "6:resolve-shaded"}));
    assert!(old.told().0);
    let after = [&before[..], &["event:shaded".to_owned()]].concat();
    assert_eq!(evening.decisions(), after);
    assert_eq!(state(&evening), SeatState::Thinking);
}

/// A client that is replaced has closed before the next one starts, since both use one home.
/// So has one whose faction was taken back and is handed over again.
#[test]
fn a_client_starts_once_the_one_before_it_has_closed() {
    let mut evening = Evening::open(at_the_handoff);
    evening.hand_over(Directorio);
    evening.hand_over(Syndicate);
    let asked = std::time::Instant::now();
    let client = evening.agents.client(Directorio).unwrap();
    evening
        .agents
        .start(Directorio, client, std::time::Instant::now(), || {})
        .unwrap();
    assert!(asked.elapsed() < CLEARING / 2, "the window does not wait");
    let done = |many: usize| {
        evening.until(|| {
            let done = evening.clients.done.lock().unwrap();
            (done.len() >= many).then(|| done[many - 2..].to_vec())
        })
    };
    assert_eq!(done(4), ["end directorio-1", "start directorio-2"]);
    evening.agents.give_up(Directorio);
    evening.hand_over(Directorio);
    let done = evening.clients.done.lock().unwrap().clone();
    assert_eq!(done[4..], ["end directorio-2", "start directorio-3"]);

    // A start that is replaced while it waits for that starts nothing, and the next one waits
    // for it all the same.
    evening
        .agents
        .start(Directorio, client, std::time::Instant::now(), || {})
        .unwrap();
    evening.start_fresh(Directorio);
    let done = evening.clients.done.lock().unwrap().clone();
    assert_eq!(done[6..], ["end directorio-3", "start directorio-5"]);
}

/// A silent agent is told once to go on. That is over as soon as the table hears from it, or
/// wants it no more, and says nothing then.
#[test]
fn a_wake_ends_as_the_table_hears_from_the_session() {
    let mut evening = Evening::open(at_the_handoff);
    let launch = evening.hand_over(Directorio);
    let started = News {
        faction: Directorio,
        asked: Asked::HandOver,
        became: Became::Called,
    };
    assert_eq!(evening.news(), [started]);
    let woken = |evening: &Evening| {
        let agents = &evening.agents;
        (agents.waking(Directorio), agents.woken(Directorio))
    };
    assert_eq!(woken(&evening), (false, false));
    for _ in 0..2 {
        evening
            .agents
            .wake(Directorio, std::time::Instant::now(), || {})
            .unwrap();
    }
    assert_eq!(woken(&evening), (true, true));
    evening.agents.heard(Directorio);
    assert_eq!(woken(&evening), (false, false));
    let done = |evening: &Evening| evening.clients.done.lock().unwrap()[1..].to_vec();
    let once = ["wake directorio-1", "stop waking directorio-1"];
    evening.until(|| (done(&evening).len() == 2).then_some(()));
    assert_eq!(done(&evening), once);
    thread::sleep(Duration::from_millis(50));
    assert_eq!(evening.agents.news(), []);

    // A fresh start in the middle of one ends it too, and is told of as what it is.
    evening
        .agents
        .wake(Directorio, std::time::Instant::now(), || {})
        .unwrap();
    evening.start_fresh(Directorio);
    assert_eq!(woken(&evening), (false, false));
    let came: Vec<Asked> = evening.news().iter().map(|it| it.asked).collect();
    assert_eq!(came, [Asked::StartFresh]);
    assert_eq!(launch.client, evening.agents.client(Directorio).unwrap());
}

/// #883: when a superseded `Wake` has already posted its discarded entry to `Agents`'s
/// mailbox before `start_fresh`'s worker pushes its live `News`, `Evening::news` waits
/// for the live `StartFresh` news rather than returning `[]`.
#[test]
fn start_fresh_news_ignores_superseded_wake_entry_in_mailbox() {
    let mut evening = Evening::open(at_the_handoff);
    evening.hand_over(Directorio);
    assert_eq!(evening.news().len(), 1);

    let hold_return = Arc::clone(&evening.clients.hold_return);
    evening
        .agents
        .wake(Directorio, std::time::Instant::now(), || {})
        .unwrap();
    hold_return.store(true, Ordering::SeqCst);
    evening.start_fresh(Directorio);
    // Cancelled `Wake` has exited during `end()` and posted its `given_up` entry, while
    // `StartFresh` is still paused before returning to `Agents::work`.
    evening.until(|| evening.agents.has_news().then_some(()));

    let came: Vec<Asked> = thread::scope(|scope| {
        // Keep `StartFresh` paused briefly while `evening.news()` runs so a single `has_news()`
        // check would return `[]`; the live-news loop does not depend on this delay.
        scope.spawn(move || {
            thread::sleep(Duration::from_millis(40));
            hold_return.store(false, Ordering::SeqCst);
        });
        evening.news().into_iter().map(|it| it.asked).collect()
    });
    assert_eq!(came, [Asked::StartFresh]);
}

// --- What an answer holds --------------------------------------------------------------

/// A look as the tool server words it, of what the host answered.
fn words(seat: &Seat, call: &Call, answer: &Value) -> Value {
    match seat.answer(call, &answer.to_string()) {
        Answer::Told(words) => {
            assert!(words.len() <= ROOM, "{call:?}: {} bytes", words.len());
            serde_json::from_str(&words).unwrap()
        }
        other => panic!("{other:?}"),
    }
}

/// Over random play from the standard set-up, every look fits, brief and all, and offers
/// every choice that the view does.
#[test]
fn every_look_fits_with_its_brief_and_every_choice() {
    let looked = |seed: u64| {
        let dir = tempfile::tempdir().unwrap();
        let start = Start::standard(seed);
        let mut room = Room {
            session: Session::create_from(&dir.path().join("match.json"), start).unwrap(),
            settled: true,
            commits: Vec::new(),
        };
        let mut random = seed;
        let mut most = 0;
        for step in 0..260 {
            let seen = room.session.observe();
            let back = ["back", "transfer", "remov", "ask:", "draft"];
            let on = |action: &str| !back.iter().any(|it| action.starts_with(it));
            let mut offered: Vec<_> = seen.choices.iter().filter(|it| it.supported).collect();
            if offered.iter().any(|it| on(it.action())) {
                offered.retain(|it| on(it.action()));
            }
            if offered.is_empty() {
                break;
            }
            if step % 13 == 0 {
                let look = first_look(&mut room, seen.owner);
                let told = words(&Seat::new("key"), &Call::Look, &look);
                assert!(told["brief"].is_object());
                let ids = |view: &Value| -> Vec<Value> {
                    let choices = view["choices"].as_array().into_iter().flatten();
                    choices.map(|it| it["id"].clone()).collect()
                };
                assert_eq!(ids(&told["view"]), ids(&look["view"]));
                assert_eq!(told["view"]["shortened"], Value::Null);
                most = most.max(told.to_string().len());
                most = most.max(longest_menu(&dir, &seen));
            }
            random = random
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let action = offered[(random >> 33) as usize % offered.len()].action();
            act(&mut room.session, action);
        }
        most
    };
    let most: Vec<usize> = thread::scope(|scope| {
        let runs = [3, 11, 29, 47, 5, 8].map(|seed| scope.spawn(move || looked(seed)));
        runs.into_iter().map(|run| run.join().unwrap()).collect()
    });
    eprintln!("the longest looks: {most:?} of {ROOM} bytes");
}

/// The longest choices of the transfers and removals that `seen` offers, which the walk
/// itself keeps clear of, each entered from a copy of the save. An answer without
/// the brief loses nothing of them. One with it may, and then it says how to read more.
fn longest_menu(dir: &tempfile::TempDir, seen: &cuba_libre_unfolded::Observation) -> usize {
    let menus = seen.choices.iter().filter(|it| {
        let menu = |name: &str| it.action().starts_with(name);
        it.supported && (menu("transfer") || menu("removal") || menu("remove"))
    });
    let mut longest = 0;
    for menu in menus {
        let copy = dir.path().join("menu.json");
        std::fs::copy(dir.path().join("match.json"), &copy).unwrap();
        let mut room = Room {
            session: Session::open(&copy, None).unwrap(),
            settled: true,
            commits: Vec::new(),
        };
        act(&mut room.session, menu.action());
        let owner = room.session.observe().owner;
        let mut look = first_look(&mut room, owner);
        let looked = words(&Seat::new("key"), &Call::Look, &look);
        let shortened = looked["view"]["shortened"].to_string();
        let whole = !shortened.contains("shown");
        assert!(whole || shortened.contains("`wait`"), "{shortened}");
        longest = longest.max(looked.to_string().len());
        look.as_object_mut().unwrap().remove("brief");
        let told = words(&Seat::new("key"), &Call::Wait, &look);
        let shortened = told["view"]["shortened"].to_string();
        assert!(
            !shortened.contains("shown"),
            "{}: {shortened}",
            menu.action()
        );
        // What a removal ends (and its notes or refused explanation) is the same for each:
        // a choice may name the one that has it instead.
        let field = |view: &Value, id: &str, path: &str| {
            let choices = view["choices"].as_array().unwrap();
            let choice = choices.iter().find(|it| it["id"] == id).unwrap();
            choice.pointer(path).cloned().unwrap_or(Value::Null)
        };
        for choice in look["view"]["choices"].as_array().unwrap() {
            let id = choice["id"].as_str().unwrap();
            for path in ["/preview/unavailable", "/preview/notes"] {
                let (sent, mut read) = (
                    field(&look["view"], id, path),
                    field(&told["view"], id, path),
                );
                if let Some(same) = read.as_str() {
                    let first = same.strip_prefix("The same as in ").unwrap();
                    read = field(&told["view"], first, path);
                }
                let none = sent == json!([]) && read.is_null();
                assert!(none || read == sent, "{id} {path}: {read}");
            }
            if choice["supported"] == false {
                let (sent, mut read) = (
                    field(&look["view"], id, "/explanation"),
                    field(&told["view"], id, "/explanation"),
                );
                if let Some(same) = read.as_str()
                    && let Some(first) = same.strip_prefix("The same as in ")
                {
                    read = field(&told["view"], first, "/explanation");
                }
                assert_eq!(read, sent, "{id} /explanation: {read}");
            }
            // What it removes is told as a row or in words.
            let removes = &choice["preview"]["removed"];
            let read = told["view"]["choices"].as_array().unwrap().iter();
            let read = &read.clone().find(|it| it["id"] == id).unwrap()["preview"];
            if read["removed"].is_null() && removes.as_array().is_some_and(|it| !it.is_empty()) {
                let words = read["on_commit"].to_string();
                for row in removes.as_array().unwrap() {
                    let kind = row["kind"].as_str().unwrap().trim_end_matches('s');
                    let faction = row["faction"].as_str().unwrap().replace("M26", "26July");
                    let state = row["state"].as_str().unwrap().replace("Ordinary", "");
                    let count = row["count"].to_string();
                    let all = [&count, &faction, kind, &state, "to Available"];
                    assert!(all.iter().all(|it| words.contains(it)), "{row}: {words}");
                }
                assert!(shortened.contains("`on_commit`"), "{shortened}");
            }
        }
        longest = longest.max(told.to_string().len());
    }
    longest
}

/// What the host answers the first look of a session launched for `faction` in `room`.
fn first_look(room: &mut Room, faction: Faction) -> Value {
    let mut host = Host::<u32>::new();
    let now = std::time::Instant::now();
    host.launch(faction, "key");
    let mut ask = |request: Value| {
        let mut answers = host.receive(&request.to_string(), 0, room, now);
        answers.pop().map(|(_, answer)| answer)
    };
    assert_eq!(ask(json!({"op": "runs", "key": "key"})), None);
    let sat = ask(json!({"op": "sit", "key": "key"})).unwrap();
    ask(json!({"op": "observe", "player": sat["player"]})).unwrap()
}

/// A match so long that its reports and proclamations do not fit: the newest are shown, and
/// the rest can be read back to the first, each once and in order.
#[test]
fn a_long_match_is_told_from_its_end_and_read_back_to_its_start() {
    let mut s = Sitting::at_the_handoff();
    s.host.launch(Directorio, "key");
    s.send(json!({"op": "runs", "key": "key"}));
    let sat = s.ask(json!({"op": "sit", "key": "key"}));
    let mut look = s.ask(json!({"op": "observe", "player": sat["player"]}));
    let one = look["view"]["results"][0].clone();
    let numbered = |n: usize| {
        let mut report = one.clone();
        report["numbered"] = json!(n);
        report
    };
    let of = |list: &Value| -> Vec<u64> {
        let list = list.as_array().unwrap();
        list.iter()
            .map(|it| it["numbered"].as_u64().unwrap())
            .collect()
    };
    look["view"]["results"] = (0..150).map(numbered).collect();
    look["view"]["proclamations"]["published"] = (0..100)
        .map(|n| json!({"numbered": n, "card": 17, "author": "M26", "text": "¡".repeat(400)}))
        .collect();
    let seat = Seat::new("key");
    let told = words(&seat, &Call::Look, &look);
    for (all, shown, what, name, count) in [
        (
            150,
            &told["view"],
            Past::Results,
            "results",
            "earlier_results",
        ),
        (
            100,
            &told["view"]["proclamations"],
            Past::Proclamations,
            "proclamations",
            "earlier_proclamations",
        ),
    ] {
        let field = if what == Past::Results {
            "results"
        } else {
            "published"
        };
        let mut read = of(&shown[field]);
        let mut before = shown[count].as_u64().unwrap();
        assert!(!read.is_empty() && before > 0, "{name}: {before}");
        while before > 0 {
            let call = Call::Earlier {
                what,
                before: usize::try_from(before).unwrap(),
            };
            let more = words(&seat, &call, &look);
            read.splice(0..0, of(&more[name]));
            before = more[count].as_u64().unwrap();
        }
        assert_eq!(read, (0..all).collect::<Vec<u64>>(), "{name}");
    }

    // From then on only what is new is told, with the last report, which may have gone on.
    look["view"]["results"] = (0..152).map(numbered).collect();
    look["status"] = json!("decision");
    let next = words(&seat, &Call::Wait, &look);
    assert_eq!(of(&next["view"]["results"]), [149, 150, 151]);
    assert_eq!(next["view"]["earlier_results"], 149);
}

/// A decision with more choices than an answer holds keeps every one that can be made, and
/// says what it left out. Its choices are copies of the longest that the hand-off's course
/// offered and refused.
#[test]
fn a_decision_too_long_for_an_answer_keeps_every_choice_that_can_be_made() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = Session::create_seeded(&dir.path().join("match.json"), 5).unwrap();
    let mut seen: Vec<Value> = Vec::new();
    for action in HANDOFF {
        let offered = serde_json::to_value(&session.observe().choices).unwrap();
        seen.extend(offered.as_array().unwrap().iter().cloned());
        act(&mut session, action);
    }
    let mut room = Room {
        session,
        settled: true,
        commits: Vec::new(),
    };
    let look = first_look(&mut room, Directorio);
    let many = |supported: bool, number: usize| {
        let like = seen.iter().filter(|it| it["supported"] == supported);
        let like = like.max_by_key(|it| it.to_string().len()).unwrap();
        (0..number).map(move |n| {
            let mut choice = like.clone();
            choice["id"] = json!(format!("5:{supported}:{n}"));
            choice
        })
    };
    for (can, cannot) in [(12, 60), (30, 200), (60, 200)] {
        let mut look = look.clone();
        look["view"]["choices"] = many(true, can).chain(many(false, cannot)).collect();
        let told = words(&Seat::new("key"), &Call::Look, &look);
        let choices = told["view"]["choices"].as_array().unwrap();
        let kept = |supported: bool| {
            choices
                .iter()
                .filter(|it| it["supported"] == supported)
                .count()
        };
        assert_eq!(kept(true), can, "{can} and {cannot}");
        // What is gone is said: a field that is just missing means that there is none.
        let shortened = told["view"]["shortened"].to_string();
        if kept(false) < cannot {
            let left_out = format!("{cannot} refused choices are not shown");
            assert!(
                kept(false) == 0 && shortened.contains(&left_out),
                "{shortened}"
            );
        }
        for (field, of) in [
            ("preview", true),
            ("explanation", true),
            ("remedies", false),
        ] {
            let had = |choices: &[Value]| {
                let mut of = choices.iter().filter(|it| it["supported"] == of);
                of.any(|it| !it[field].is_null() && it[field] != json!([]))
            };
            let sent = look["view"]["choices"].as_array().unwrap();
            if had(sent) && !had(choices) && kept(of) > 0 {
                assert!(shortened.contains(field), "{field}: {shortened}");
            }
        }
        assert!(told["brief"].is_object() && told["view"]["state"].is_object());
    }
}
