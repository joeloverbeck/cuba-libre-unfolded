//! The faction seats at the running table (#203): the socket agent sessions play on, and
//! what the human's seat controls do (`seat_cards`, #206). What a session may do and see
//! is the library's (`crate::faction_seats`), driven here once per frame; the windowless
//! table hosts it the same way, on the frames its seat's requests run.
//!
//! The controls have the table start an agent for Government, 26July, Directorio or
//! Syndicate (`crate::agent_clients`), and take the faction back. F1 to F4 hand one over to
//! a session that the human starts, and take it back too. Each way has a socket of its own,
//! which opens at the first hand-over and closes with the table. That ends every session,
//! and closes every client that the table started.
use super::seat_cards::{Line, Press};
use super::*;
use crate::agent_clients::{Agents, Became, Client, News, Rooms};
use crate::faction_seats::{self as seats, Answer, Host, Player, SeatState, Stands};
use crate::player_folders::Places;
use crate::reports::Report;
use crate::save::{Proclamation, Submit};
use serde_json::{Value, json};
use std::{path::Path, time::Instant};
use unfolded_tabletop::agent_transport::{
    Protocol, Reply, Transport, Unopened, Waker, window_waker,
};
use unfolded_tabletop::seat::socket::Unclaimable;

/// The key of each faction's seat, in `Faction::ALL`'s order.
pub(super) const KEYS: [KeyCode; 4] = [KeyCode::F1, KeyCode::F2, KeyCode::F3, KeyCode::F4];

/// The same keys' names.
pub(super) const KEY_NAMES: [&str; 4] = ["F1", "F2", "F3", "F4"];

#[derive(Resource)]
pub(super) struct FactionSeats {
    host: Host<Reply>,
    /// Open from the first hand-over to a session of the human's on.
    transport: Option<Transport>,
    socket: PathBuf,
    /// Open from the first start of an agent on.
    launched: Option<Transport>,
    /// The agents that the table starts. `None` where the game has no data directory.
    agents: Option<Agents>,
    clipboard: Clipboard,
}

/// Where a seat's line is copied to.
enum Clipboard {
    /// The desktop's, opened at the first copy. It holds the text while the table runs.
    Desktop(Option<arboard::Clipboard>),
    /// The windowless table's own: what was copied last. It never reaches the desktop's.
    Own(Option<String>),
}

impl Clipboard {
    fn copy(&mut self, text: &str) -> Result<(), String> {
        match self {
            Self::Desktop(clipboard) => {
                let clipboard = match clipboard {
                    Some(clipboard) => clipboard,
                    None => clipboard
                        .insert(arboard::Clipboard::new().map_err(|error| error.to_string())?),
                };
                clipboard.set_text(text).map_err(|error| error.to_string())
            }
            Self::Own(copied) => {
                *copied = Some(text.to_owned());
                Ok(())
            }
        }
    }
}

impl FactionSeats {
    pub(super) fn new(options: &Options, windowless: bool) -> Self {
        let rooms = Places::here().map(|places| Rooms {
            data: places.data().to_owned(),
            save: options.save.clone(),
        });
        // Asked now: once the game is built anew, its path no longer says where it is.
        let program = std::env::current_exe().ok();
        let agents = rooms
            .zip(program)
            .map(|(rooms, program)| Agents::official(rooms, program));
        Self::with(options.players.clone(), windowless, agents)
    }

    fn with(socket: Option<PathBuf>, windowless: bool, agents: Option<Agents>) -> Self {
        Self {
            host: Host::with_hung_up(Reply::hung_up),
            transport: None,
            socket: socket.unwrap_or_else(seats::default_socket),
            launched: None,
            agents,
            clipboard: if windowless {
                Clipboard::Own(None)
            } else {
                Clipboard::Desktop(None)
            },
        }
    }

    /// Do what the human pressed, and what the notice of it is. The card shows a
    /// hand-over, a take-back and a copied line, so only a failure is drawn. An agent that
    /// cannot be started is a [trouble](notice::Trouble).
    fn press(
        &mut self,
        press: Press,
        ui: &mut Interface,
        waker: &Option<Waker>,
    ) -> Option<notice::Notice> {
        ui.choosing = None;
        match press {
            Press::Choose(faction) if self.host.player(faction) == Player::Human => {
                ui.choosing = Some(faction);
                None
            }
            Press::Launch(faction, client) if self.host.player(faction) == Player::Human => {
                notice::forget_trouble(ui, faction);
                match self.launch(faction, client, waker) {
                    Ok(notice) => Some(notice),
                    Err(why) => {
                        let text = format!("{} is still yours. {why}", faction.name());
                        eprintln!("Faction seats: {text}");
                        notice::keep_trouble(ui, faction, text);
                        None
                    }
                }
            }
            Press::HandOver(faction) if self.host.player(faction) == Player::Human => {
                notice::forget_trouble(ui, faction);
                Some(self.hand_over(faction, waker))
            }
            Press::TakeBack(faction) if self.host.player(faction) != Player::Human => {
                notice::forget_trouble(ui, faction);
                self.take_back(faction);
                Some(notice::Notice::success(format!(
                    "You play {} again.",
                    faction.name()
                )))
            }
            Press::Copy(faction) if self.host.player(faction) == Player::Nobody => {
                let text = seats::line(faction, &self.socket, Places::here().as_ref());
                let failed = self.clipboard.copy(&text).err();
                if let Some(failed) = &failed {
                    // The sheet says so, and shows the line to type.
                    eprintln!("Faction seats: the line was not copied: {failed}");
                }
                ui.line = Some(Line {
                    faction,
                    text,
                    failed,
                });
                None
            }
            // The seat changed hands before the press was read.
            _ => None,
        }
    }

    fn take_back(&mut self, faction: Faction) {
        if let Some(agents) = &mut self.agents {
            agents.give_up(faction);
        }
        send(self.host.take_back(faction));
    }

    /// Hand `faction` to an agent, and start `client` for it. Whether it can play is found
    /// out on another thread, and is [news](Self::hear).
    fn launch(
        &mut self,
        faction: Faction,
        client: Client,
        waker: &Option<Waker>,
    ) -> Result<notice::Notice, String> {
        let Some(agents) = &mut self.agents else {
            return Err(
                "Cannot start an agent: this computer names no home directory for the \
                        game's data."
                    .into(),
            );
        };
        if self.launched.is_none() {
            let rooms = agents.rooms();
            let opened = rooms
                .make()
                .map_err(|error| {
                    let data = rooms.data.display();
                    format!("Cannot start an agent: {data} cannot be written ({error}).")
                })
                .and_then(|()| {
                    Transport::open(&rooms.socket(), PlayerProtocol, waker.clone())
                        .map_err(|refused| unopened_for_agents(&refused))
                });
            self.launched = Some(opened?);
        }
        let wake = waker.clone();
        let started = agents.start(faction, client, move || {
            if let Some(wake) = wake {
                wake();
            }
        });
        self.host
            .launch(faction, &started.map_err(|why| why.to_string())?);
        Ok(notice::Notice::success(format!(
            "{} is starting to play {}.",
            client.title(),
            faction.name()
        )))
    }

    /// Hear what became of the agents that were started, and keep what went wrong for the
    /// human to read. A faction whose agent cannot play is theirs again. One that was silent
    /// may sit down after all, and then nothing is wrong with it.
    fn hear(&mut self, ui: &mut Interface) {
        let news = self.agents.as_mut().map(Agents::news).unwrap_or_default();
        for News { faction, became } in news {
            let text = match became {
                Became::Called => continue,
                Became::Failed(why) => {
                    self.take_back(faction);
                    format!("{} is yours again. {why}", faction.name())
                }
                Became::Silent(why) => format!("{}: {why}", faction.name()),
            };
            eprintln!("Faction seats: {text}");
            notice::keep_trouble(ui, faction, text);
        }
        for faction in Faction::ALL {
            if self.host.player(faction) == Player::Agent {
                notice::forget_trouble(ui, faction);
            }
        }
    }

    /// The sockets that are open.
    fn open(&self) -> impl Iterator<Item = &Transport> {
        self.transport.iter().chain(&self.launched)
    }

    fn hand_over(&mut self, faction: Faction, waker: &Option<Waker>) -> notice::Notice {
        if self.transport.is_none() {
            match Transport::open(&self.socket, PlayerProtocol, waker.clone()) {
                Ok(transport) => self.transport = Some(transport),
                Err(refused) => return notice::Notice::error(unopened(&refused)),
            }
        }
        self.host.hand_over(faction);
        notice::Notice::success(format!(
            "{} is handed over, and an agent session may join as it on {}.",
            faction.name(),
            self.socket.display()
        ))
    }

    /// End every session, every client that the table started, and the sockets.
    fn close(&mut self) {
        const REASON: &str = "The table closed.";
        if let Some(agents) = &mut self.agents {
            Faction::ALL.into_iter().for_each(|it| agents.give_up(it));
        }
        send(self.host.close(REASON));
        let open = self
            .transport
            .take()
            .into_iter()
            .chain(self.launched.take());
        open.for_each(Transport::close);
    }
}

impl Drop for FactionSeats {
    fn drop(&mut self) {
        self.close();
    }
}

fn send(answers: Vec<Answer<Reply>>) {
    for (reply, answer) in answers {
        reply.send(answer.to_string());
    }
}

fn unopened(refused: &Unopened) -> String {
    match refused {
        Unopened::Unclaimed(refused) => match refused.cause() {
            Unclaimable::Answered => format!(
                "Cannot hand a faction over: another game answers on {}. Close it, or start this one with --player-socket.",
                refused.path().display()
            ),
            _ => format!("Cannot hand a faction over: {refused}"),
        },
        other => format!("Cannot hand a faction over: {other}"),
    }
}

fn unopened_for_agents(refused: &Unopened) -> String {
    match refused {
        Unopened::Unclaimed(claim) if matches!(claim.cause(), Unclaimable::Answered) => {
            "Cannot start an agent: another running game has this match open, with agents of its own. Close it first.".into()
        }
        other => format!("Cannot start an agent: {other}"),
    }
}

/// The transport's own words: the table's end, and a wait with a period at a table that
/// runs no frames to end it.
struct PlayerProtocol;

impl Protocol for PlayerProtocol {
    fn players(&self) -> &str {
        "Faction seats"
    }

    fn closed(&self) -> String {
        seats::closed("The table closed.").to_string()
    }

    fn unanswered(&self, request: &str) -> Option<(Duration, String)> {
        let request: Value = serde_json::from_str(request).ok()?;
        let period = Duration::from_secs(request["timeout_seconds"].as_u64()?);
        let mut answer = seats::nothing_yet(request["player"].as_str()?);
        if request["op"] == "choose" {
            // The table may never have read the choice.
            answer["choice"] = json!({"id": request["id"], "status": "unknown"});
        }
        Some((
            period.saturating_add(Duration::from_secs(5)),
            answer.to_string(),
        ))
    }
}

/// The table as a session reaches it.
struct Sitting<'a> {
    play: &'a mut Play,
    ui: &'a mut Interface,
    settled: bool,
}

impl Sitting<'_> {
    fn session(&self) -> &Session {
        self.play.session.as_ref().expect("An admitted match")
    }
}

impl seats::Table for Sitting<'_> {
    fn game(&self) -> &Game {
        self.session().game()
    }

    fn reports(&self) -> Vec<Report> {
        self.session().reports()
    }

    fn proclamations(&self) -> &[Proclamation] {
        self.session().proclamations()
    }

    fn settled(&self) -> bool {
        // A publication can open the reader inside this batch. Later requests and
        // the final poll must consult the modal even before the next frame.
        self.settled && !self.ui.proclamation_reader.is_open()
    }

    fn commit(&mut self, faction: Faction, revision: u64, choice: &str) -> Result<(), String> {
        match submit(self.play, self.ui, faction, revision, choice) {
            Ok(after) => {
                self.ui.choice.agent_decided(&after);
                // The next choice waits for this one's consequences.
                self.settled = false;
                self.ui.dirty = true;
                Ok(())
            }
            Err(failure) => {
                // The human is to know of a save that cannot be written.
                if matches!(failure, Submit::Save(_)) {
                    self.ui.notice = notice::Notice::failed(&failure);
                    self.ui.dirty = true;
                }
                Err(failure.to_string())
            }
        }
    }
    fn publish(
        &mut self,
        faction: Faction,
        revision: u64,
        card: u8,
        text: &str,
    ) -> Result<(), String> {
        let result = self
            .play
            .session
            .as_mut()
            .expect("An admitted match")
            .publish(faction, revision, card, text);
        match &result {
            Ok(()) => {
                let session = self.play.session.as_ref().expect("An admitted match");
                self.ui.proclamation_reader.receive(session);
                self.ui.dirty = true;
            }
            Err(failure @ Submit::Save(_)) => {
                self.ui.notice = notice::Notice::failed(failure);
                self.ui.dirty = true;
            }
            Err(Submit::Refused(_)) => {}
        }
        result.map_err(|failure| failure.to_string())
    }
}

/// The faction seats' frame: what the human pressed, then every request that arrived,
/// then the held ones, and the seats' states as they are then. It runs after the human's
/// own input and before the table shows what was decided, so an agent's roll and card
/// start from this frame's clock too.
pub(super) fn serve(world: &mut World) {
    if world.resource::<Play>().session.is_none() {
        return;
    }
    let now = Instant::now();
    let mut pressed = std::mem::take(&mut world.resource_mut::<Interface>().presses);
    let keys = world.resource::<ButtonInput<KeyCode>>();
    let host = &world.resource::<FactionSeats>().host;
    pressed.extend(
        Faction::ALL
            .into_iter()
            .filter(|faction| keys.just_pressed(KEYS[faction.index()]))
            .map(|faction| match host.player(faction) {
                Player::Human => Press::HandOver(faction),
                _ => Press::TakeBack(faction),
            }),
    );
    let settled = holding(world).is_some_and(|holding| holding.is_empty());
    let waker = window_waker(world);
    world.resource_scope(|world, mut seats: Mut<FactionSeats>| {
        world.resource_scope(|world, mut play: Mut<Play>| {
            let mut ui = world.resource_mut::<Interface>();
            let seats = &mut *seats;
            for press in pressed {
                if let Some(notice) = seats.press(press, &mut ui, &waker) {
                    eprintln!("Faction seats: {}", notice.text);
                    ui.notice = notice;
                }
                ui.dirty = true;
            }
            seats.hear(&mut ui);
            let arrived: Vec<_> = seats.open().map(Transport::take).collect();
            if arrived.is_empty() {
                return;
            }
            // What the human handed over takes none of their input from this frame on.
            show(seats, &play, &mut ui, now);
            let mut sitting = Sitting {
                play: &mut play,
                ui: &mut ui,
                settled,
            };
            for incoming in arrived.into_iter().flatten() {
                send(
                    seats
                        .host
                        .receive(&incoming.line, incoming.reply, &mut sitting, now),
                );
            }
            send(seats.host.poll(&mut sitting, Reply::hung_up, now));
            show(seats, &play, &mut ui, now);
        });
    });
}

/// Have the window show the seats' states, and put the sheet away once its seat no longer
/// waits for a session.
fn show(seats: &FactionSeats, play: &Play, ui: &mut Interface, now: Instant) {
    let Some(session) = &play.session else {
        return;
    };
    let players = seats.host.players();
    let mixed = players.contains(&Player::Human) && players.contains(&Player::Agent);
    if ui.mixed_seats != mixed {
        ui.mixed_seats = mixed;
        ui.dirty = true;
        if !mixed && ui.choice.focus.as_deref() == Some(proclamation_composer::WRITE) {
            ui.choice.focus = None;
        }
        if !mixed && ui.transfer.focus.as_deref() == Some(proclamation_composer::WRITE) {
            ui.transfer.focus = None;
        }
    }
    let states = seats.host.states(session.game(), now);
    if ui.seats != states {
        let played = ui.played();
        ui.seats = states;
        ui.dirty = true;
        if ui.played() != played {
            let played = ui.played();
            ui.editions.seated(
                &session.observe(),
                |told| session.reports_since(told),
                played,
            );
        }
    }
    if ui
        .line
        .as_ref()
        .is_some_and(|line| states[line.faction.index()] != SeatState::Awaiting)
    {
        ui.line = None;
        ui.dirty = true;
    }
    if ui.choosing.is_some_and(|faction| !ui.plays(faction)) {
        ui.choosing = None;
        ui.dirty = true;
    }
}

/// The table closes with the app, and its sessions are told before the app is gone.
pub(super) fn close(mut exits: MessageReader<AppExit>, mut seats: ResMut<FactionSeats>) {
    if exits.read().next().is_some() {
        seats.close();
    }
}

/// What holds an agent's choice, when an agent can make one.
fn holding(world: &mut World) -> Option<Vec<String>> {
    world.resource::<FactionSeats>().open().next()?;
    Some(settled::holding(world))
}

/// Whether the seats have work that only frames do: a request nobody read, a dead client's
/// wait, an answer whose moment has come, a held choice that waits only for time, or a
/// state the window does not show yet, such as a silence a minute longer.
pub(super) fn due(world: &mut World) -> bool {
    let Some(holding) = holding(world) else {
        return false;
    };
    let showing = settled::result_showing(world);
    let seats = world.resource::<FactionSeats>();
    let Some(session) = &world.resource::<Play>().session else {
        return false;
    };
    let held = Faction::ALL
        .into_iter()
        .any(|faction| seats.host.holds_choice(faction));
    let now = Instant::now();
    seats.open().any(Transport::waiting)
        || seats.agents.as_ref().is_some_and(Agents::has_news)
        || world.resource::<Interface>().seats != seats.host.states(session.game(), now)
        || seats
            .host
            .due(session.game(), holding.is_empty(), Reply::hung_up, now)
        || (held && showing)
}

/// Each faction's seat as the development seat reports it, with what holds an agent's
/// choice and which agent's faction the table waits for.
pub(super) fn observe(world: &mut World) -> Value {
    let holding = holding(world);
    let seats = world.resource::<FactionSeats>();
    let Some(session) = &world.resource::<Play>().session else {
        return Value::Null;
    };
    let game = session.game();
    let now = Instant::now();
    let factions: Vec<Value> = Faction::ALL
        .into_iter()
        .map(|faction| {
            let mut seat = json!(seats.host.state(faction, game, now));
            seat["faction"] = json!(faction);
            seat["waits"] = json!(seats.host.waits(faction));
            seat["holds_choice"] = json!(seats.host.holds_choice(faction));
            let client = seats.agents.as_ref().and_then(|it| it.client(faction));
            seat["client"] = json!(client.map(Client::name));
            seat["client_runs"] = json!(seats.host.client_runs(faction));
            seat
        })
        .collect();
    let owner = game.owner();
    let awaited = (Stands::of(game) == Stands::Open && seats.host.player(owner) != Player::Human)
        .then_some(owner);
    json!({
        "factions": factions,
        "awaits": awaited,
        "holding": holding,
        "socket": seats.transport.as_ref().map(|_| Path::new(&seats.socket)),
        "copied": match &seats.clipboard {
            Clipboard::Own(copied) => copied.as_deref(),
            Clipboard::Desktop(_) => None,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent_clients::{Clients, Launch, Refused, Stopped};
    use std::io::Write;
    use std::os::unix::net::UnixStream;
    use std::sync::{Arc, Mutex};

    /// A computer on which no client may play, until the attempt is given up.
    struct NotReady {
        waits: bool,
        /// Whether a client runs all the same, and says nothing.
        runs: bool,
        /// The key of the last launch.
        key: Arc<Mutex<String>>,
    }

    impl Clients for NotReady {
        fn clear(&self, _: &Rooms) {}
        fn start(&self, launch: &Launch, stopped: Stopped) -> Result<(), Refused> {
            self.key.lock().unwrap().clone_from(&launch.key);
            while self.waits && !stopped() {
                std::thread::sleep(Duration::from_millis(1));
            }
            Err(Refused {
                why: "Codex is not signed in.".into(),
                remedy: "Sign it in.".into(),
                client_runs: self.runs,
            })
        }
    }

    fn seats(dir: &Path, waits: bool) -> FactionSeats {
        seats_with(dir, waits, false).0
    }

    /// The seats, and where the key of the last launch is.
    fn seats_with(dir: &Path, waits: bool, runs: bool) -> (FactionSeats, Arc<Mutex<String>>) {
        let key = Arc::default();
        let clients = NotReady {
            waits,
            runs,
            key: Arc::clone(&key),
        };
        let rooms = Rooms {
            data: dir.join("data"),
            save: dir.join("match.json"),
        };
        let agents = Agents::new(rooms, Arc::new(clients));
        let seats = FactionSeats::with(Some(dir.join("players.sock")), true, Some(agents));
        (seats, key)
    }

    fn until(mut done: impl FnMut() -> bool) {
        let end = Instant::now() + Duration::from_secs(10);
        while !done() {
            assert!(Instant::now() < end, "it never came");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    const PLAYED: Faction = Faction::M26;

    fn troubles(ui: &Interface) -> Vec<&str> {
        ui.troubles.iter().map(|it| it.text.as_str()).collect()
    }

    /// **Hand over** starts nothing until a client is chosen, and a client that may not play
    /// gives the faction back with the reason and the remedy. The pasted route stays shut.
    #[test]
    fn a_failed_prerequisite_gives_the_faction_back_with_its_remedy() {
        let dir = tempfile::tempdir().unwrap();
        let mut seats = seats(dir.path(), false);
        let mut ui = Interface::default();
        assert_eq!(seats.press(Press::Choose(PLAYED), &mut ui, &None), None);
        assert_eq!(ui.choosing, Some(PLAYED));
        assert_eq!(seats.host.player(PLAYED), Player::Human);
        assert!(!dir.path().join("data").exists(), "nothing is prepared yet");

        let launch = Press::Launch(PLAYED, Client::Codex);
        let notice = seats.press(launch, &mut ui, &None).unwrap();
        assert_eq!(notice.kind, notice::Kind::Success, "{}", notice.text);
        assert_eq!(ui.choosing, None);
        assert_eq!(seats.host.player(PLAYED), Player::Nobody);
        until(|| seats.agents.as_ref().unwrap().has_news());
        seats.hear(&mut ui);
        assert_eq!(
            troubles(&ui),
            ["26July is yours again. Codex is not signed in. Sign it in."]
        );
        assert_eq!(seats.host.player(PLAYED), Player::Human);
        assert!(seats.transport.is_none(), "no pasted session may join");
    }

    /// A client that runs and says nothing keeps the faction, which it may still play. The
    /// human reads what may be wrong, once.
    #[test]
    fn a_silent_client_keeps_the_faction_and_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let mut seats = seats_with(dir.path(), false, true).0;
        let mut ui = Interface::default();
        seats.press(Press::Launch(PLAYED, Client::Codex), &mut ui, &None);
        until(|| seats.agents.as_ref().unwrap().has_news());
        seats.hear(&mut ui);
        assert_eq!(
            troubles(&ui),
            ["26July: Codex is not signed in. Sign it in."]
        );
        assert_eq!(seats.host.player(PLAYED), Player::Nobody);
        notice::put_away(&mut ui);
        seats.hear(&mut ui);
        assert_eq!(troubles(&ui), [""; 0]);
    }

    /// unfolded-tabletop#305: with several agents started in a row, what went wrong with each
    /// is kept until that faction is handed over again.
    #[test]
    fn each_failed_start_is_kept_while_others_start() {
        let dir = tempfile::tempdir().unwrap();
        let mut seats = seats(dir.path(), false);
        let mut ui = Interface::default();
        let fails = |seats: &mut FactionSeats, ui: &mut Interface, faction| {
            seats.press(Press::Launch(faction, Client::Codex), ui, &None);
            until(|| seats.agents.as_ref().unwrap().has_news());
            seats.hear(ui);
        };
        let why = |faction: Faction| {
            let name = faction.name();
            format!("{name} is yours again. Codex is not signed in. Sign it in.")
        };
        fails(&mut seats, &mut ui, Faction::Directorio);
        fails(&mut seats, &mut ui, Faction::Syndicate);
        let both = [Faction::Directorio, Faction::Syndicate].map(why);
        assert_eq!(troubles(&ui), both);

        // Asking which client is to play starts nothing, and the reason is still there to read.
        seats.press(Press::Choose(Faction::Directorio), &mut ui, &None);
        assert_eq!(troubles(&ui), both);
        let again = Press::Launch(Faction::Directorio, Client::ClaudeCode);
        seats.press(again, &mut ui, &None);
        assert_eq!(troubles(&ui), [why(Faction::Syndicate)]);
    }

    /// A silent agent's client still runs, so its session may sit down after all.
    #[test]
    fn nothing_is_wrong_with_a_silent_agent_that_sits_down() {
        let dir = tempfile::tempdir().unwrap();
        let (mut seats, key) = seats_with(dir.path(), false, true);
        let mut play = test_play(dir.path().join("match.json"));
        let mut ui = Interface::default();
        seats.press(Press::Launch(PLAYED, Client::Codex), &mut ui, &None);
        until(|| seats.agents.as_ref().unwrap().has_news());
        seats.hear(&mut ui);
        assert_eq!(troubles(&ui).len(), 1);

        let socket = seats.agents.as_ref().unwrap().rooms().socket();
        let mut calls = Vec::new();
        for op in ["runs", "sit"] {
            let mut call = UnixStream::connect(&socket).unwrap();
            let request = serde_json::json!({"op": op, "key": *key.lock().unwrap()});
            writeln!(call, "{request}").unwrap();
            calls.push(call);
            until(|| {
                let arrived: Vec<_> = seats.open().flat_map(Transport::take).collect();
                let mut sitting = Sitting {
                    play: &mut play,
                    ui: &mut ui,
                    settled: true,
                };
                let come = !arrived.is_empty();
                for it in arrived {
                    let now = Instant::now();
                    send(seats.host.receive(&it.line, it.reply, &mut sitting, now));
                }
                come
            });
        }
        assert_eq!(seats.host.player(PLAYED), Player::Agent);
        seats.hear(&mut ui);
        assert_eq!(troubles(&ui), [""; 0]);
    }

    /// A start that is taken back tells nothing later, and leaves the faction the human's.
    #[test]
    fn a_start_that_is_taken_back_is_not_heard_of_again() {
        let dir = tempfile::tempdir().unwrap();
        let mut seats = seats(dir.path(), true);
        let mut ui = Interface::default();
        seats.press(Press::Launch(PLAYED, Client::ClaudeCode), &mut ui, &None);
        seats.press(Press::TakeBack(PLAYED), &mut ui, &None);
        assert_eq!(seats.host.player(PLAYED), Player::Human);
        until(|| seats.agents.as_ref().unwrap().has_news());
        seats.hear(&mut ui);
        assert_eq!(troubles(&ui), [""; 0]);
    }

    /// Two running games with one match open cannot both start agents for it, so neither
    /// clears the other's clients away.
    #[test]
    fn another_game_with_the_match_open_starts_no_agents() {
        let dir = tempfile::tempdir().unwrap();
        let (mut first, mut second) = (seats(dir.path(), true), seats(dir.path(), true));
        let mut ui = Interface::default();
        let launch = Press::Launch(PLAYED, Client::Codex);
        first.press(launch, &mut ui, &None);
        assert_eq!(second.press(launch, &mut ui, &None), None);
        let told = troubles(&ui);
        assert_eq!(told.len(), 1);
        assert!(told[0].starts_with("26July is still yours. "), "{told:?}");
        assert!(told[0].contains("another running game"), "{told:?}");
        assert_eq!(second.host.player(PLAYED), Player::Human);
        assert_eq!(first.host.player(PLAYED), Player::Nobody);
    }
}
