//! The faction seats at the running table (#203): the socket agent sessions play on, and
//! what the human's seat controls do (`seat_cards`, #206). What a session may do and see
//! is the library's (`crate::faction_seats`), driven here once per frame; the windowless
//! table hosts it the same way, on the frames its seat's requests run.
//!
//! The controls have the table start an agent for Government, 26July, Directorio or
//! Syndicate (`crate::agent_clients`), wake that agent or put a fresh one in its place, and
//! take the faction back. F1 to F4 ask which agent is to play one, as its card does, and
//! take it back. The agents' socket opens at the first start and closes with the table. That
//! ends every session and closes every client.
use super::seat_cards::{Press, Recovery, answers, focus_after};
use super::*;
use crate::agent_clients::{Agents, Asked, Became, Client, News, Refused, Rooms};
use crate::faction_seats::{self as seats, Answer, Host, Player, SeatState, Stands, Turn};
use crate::reports::Report;
use crate::save::{Proclamation, Submit};
use serde_json::{Value, json};
use std::time::Instant;
use unfolded_tabletop::agent_transport::{
    Protocol, Reply, Transport, Unopened, Waker, window_waker,
};
use unfolded_tabletop::seat::socket::Unclaimable;

/// The key of each faction's seat, in `Faction::ALL`'s order.
pub(super) const KEYS: [KeyCode; 4] = [KeyCode::F1, KeyCode::F2, KeyCode::F3, KeyCode::F4];

/// The same keys' names.
pub(super) const KEY_NAMES: [&str; 4] = ["F1", "F2", "F3", "F4"];

/// How long a recovery that was pressed keeps its place on the card and does nothing there,
/// so that the second half of a double click presses no other control.
const DOUBLE_CLICK: Duration = Duration::from_secs(1);

/// What a faction's seat card shows and which recovery it may act on now. A recovery kept
/// on the card for [`DOUBLE_CLICK`] holds its place and focus in `shown`, while `available`
/// stays `None` until that hold has elapsed.
#[derive(Clone, Copy)]
struct SeatCard {
    state: SeatState,
    shown: Option<Recovery>,
    available: Option<Recovery>,
}

#[derive(Resource)]
pub(super) struct FactionSeats {
    host: Host<Reply>,
    /// Open from the first start of an agent on.
    transport: Option<Transport>,
    /// The agents that the table starts. `None` where the game has no data directory.
    agents: Option<Agents>,
}

impl FactionSeats {
    pub(super) fn new(options: &Options) -> Self {
        let rooms = crate::data_directory::here().map(|data| Rooms {
            data,
            save: options.save.clone(),
        });
        // Asked now: once the game is built anew, its path no longer says where it is.
        let program = std::env::current_exe().ok();
        let agents = rooms
            .zip(program)
            .map(|(rooms, program)| Agents::official(rooms, program));
        Self::with(agents)
    }

    fn with(agents: Option<Agents>) -> Self {
        Self {
            host: Host::with_hung_up(Reply::hung_up),
            transport: None,
            agents,
        }
    }

    /// Do what the human pressed, and what the notice of it is. The card shows what was
    /// done, so only a failure is drawn. An agent that cannot be started or woken is a
    /// [trouble](notice::Trouble).
    fn press(
        &mut self,
        press: Press,
        turn: Option<Turn>,
        ui: &mut Interface,
        waker: &Option<Waker>,
        now: Instant,
    ) -> Option<notice::Notice> {
        // A click answers the question without moving the keyboard focus that it has.
        let focus = ui.choice.focus.as_deref();
        if focus.is_some_and(|it| answers(ui, it)) {
            ui.choice.focus = None;
        }
        ui.choosing = None;
        match press {
            Press::Choose(faction) if self.host.player(faction) == Player::Human => {
                ui.choosing = Some(faction);
                ui.choice.focus = focus_after(press);
                None
            }
            Press::Launch(faction, client) if self.host.player(faction) == Player::Human => {
                notice::forget_trouble(ui, faction);
                match self.launch(faction, client, waker, now) {
                    Ok(notice) => Some(notice),
                    Err(why) => {
                        let text = format!("{} is still yours. {why}", faction.name());
                        trouble(ui, faction, text, false);
                        None
                    }
                }
            }
            Press::Wake(faction)
                if self.available_recovery(faction, turn, now) == Some(Recovery::Wake) =>
            {
                notice::forget_trouble(ui, faction);
                let agents = self.agents.as_mut()?;
                match agents.wake(faction, now, ringing(waker)) {
                    Ok(()) => Some(notice::Notice::success(format!(
                        "The game is telling {}'s agent to go on.",
                        faction.name()
                    ))),
                    Err(why) => {
                        stays(ui, faction, &why);
                        None
                    }
                }
            }
            Press::StartFresh(faction)
                if self.available_recovery(faction, turn, now) == Some(Recovery::StartFresh) =>
            {
                notice::forget_trouble(ui, faction);
                let agents = self.agents.as_mut()?;
                let client = agents.client(faction)?;
                match agents.start(faction, client, now, ringing(waker)) {
                    Ok(key) => {
                        send(self.host.start_fresh(faction, &key));
                        Some(starting(client, faction))
                    }
                    Err(why) => {
                        stays(ui, faction, &why);
                        None
                    }
                }
            }
            Press::TakeBack(faction) if self.host.player(faction) != Player::Human => {
                notice::forget_trouble(ui, faction);
                self.take_back(faction);
                Some(notice::Notice::success(format!(
                    "You play {} again.",
                    faction.name()
                )))
            }
            // The seat changed before the press was read.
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
        now: Instant,
    ) -> Result<notice::Notice, String> {
        let Some(agents) = &mut self.agents else {
            return Err(
                "Cannot start an agent: this computer names no home directory for the \
                        game's data."
                    .into(),
            );
        };
        if self.transport.is_none() {
            let rooms = agents.rooms();
            let opened = rooms
                .make()
                .map_err(|error| {
                    let data = rooms.data.display();
                    format!("Cannot start an agent: {data} cannot be written ({error}).")
                })
                .and_then(|()| {
                    Transport::open(&rooms.socket(), PlayerProtocol, waker.clone())
                        .map_err(|refused| unopened(&refused))
                });
            self.transport = Some(opened?);
        }
        let started = agents.start(faction, client, now, ringing(waker));
        self.host
            .launch(faction, &started.map_err(|why| why.to_string())?);
        Ok(starting(client, faction))
    }

    /// Hear what became of the agents that were started or woken, and keep what went wrong
    /// for the human to read. A faction whose first agent cannot play is theirs again. One
    /// whose agent was to go on or to be replaced stays handed over with its decision open,
    /// until they start fresh or take it back.
    fn hear(&mut self, ui: &mut Interface) {
        let news = self.agents.as_mut().map(Agents::news).unwrap_or_default();
        for News {
            faction,
            asked,
            became,
        } in news
        {
            match became {
                Became::Called => {}
                Became::Silent(why) | Became::AtWork(why) => stays(ui, faction, &why),
                Became::Failed(why) if asked == Asked::HandOver => {
                    self.take_back(faction);
                    let text = format!("{} is yours again. {why}", faction.name());
                    trouble(ui, faction, text, false);
                }
                Became::Failed(why) => {
                    send(self.host.dismiss(faction));
                    stays(ui, faction, &why);
                }
            }
        }
    }

    /// Nothing is wrong any more with an agent that the table hears from, and it needs no
    /// waking. What was wrong with a client that ran is over once it has ended, and nothing is
    /// left to do about an agent's once the match can go no further.
    fn settle_troubles(&mut self, turn: Turn, ui: &mut Interface, now: Instant) {
        let goes_on = turn.stands.goes_on();
        for faction in Faction::ALL {
            match self.host.state(faction, turn, now) {
                SeatState::AtTable | SeatState::Thinking => {
                    if let Some(agents) = &mut self.agents {
                        agents.heard(faction);
                    }
                    notice::forget_trouble(ui, faction);
                }
                SeatState::Human => {}
                _ if !goes_on => notice::forget_trouble(ui, faction),
                SeatState::Gone => {
                    let ran = |it: &notice::Trouble| it.faction == faction && it.client_runs;
                    if ui.troubles.iter().any(ran) {
                        notice::forget_trouble(ui, faction);
                    }
                }
                _ => {}
            }
        }
    }

    /// What `faction`'s card shows and which recovery it may execute now.
    fn seat_card(&self, faction: Faction, turn: Turn, now: Instant) -> SeatCard {
        let state = self.host.state(faction, turn, now);
        let agents = self.agents.as_ref();
        let Some(agents) = agents.filter(|it| it.client(faction).is_some()) else {
            return SeatCard {
                state,
                shown: None,
                available: None,
            };
        };
        let state = match (state, agents.unheard(faction, now)) {
            (SeatState::Starting, Some(since)) => SeatState::Silent {
                minutes: (since.as_secs() / 60).max(1),
            },
            _ => state,
        };
        let (state, live) = match state {
            SeatState::Silent { .. } if agents.waking(faction) => {
                (SeatState::Waking, Some(Recovery::StartFresh))
            }
            SeatState::Silent { .. } if !agents.woken(faction) => (state, Some(Recovery::Wake)),
            SeatState::Silent { .. } | SeatState::Gone => (state, Some(Recovery::StartFresh)),
            _ => (state, None),
        };
        if !turn.stands.goes_on() {
            return SeatCard {
                state,
                shown: None,
                available: None,
            };
        }
        match self.just_pressed(faction, now) {
            Some(held) => SeatCard {
                state,
                shown: Some(held),
                available: None,
            },
            None => SeatCard {
                state,
                shown: live,
                available: live,
            },
        }
    }

    /// The recovery a press for `faction` may execute now, if any.
    fn available_recovery(
        &self,
        faction: Faction,
        turn: Option<Turn>,
        now: Instant,
    ) -> Option<Recovery> {
        turn.and_then(|turn| self.seat_card(faction, turn, now).available)
    }

    /// Each faction's seat as its card shows it: the host's state of it with what is known
    /// of the agent that the table started there, and what the card offers when that agent
    /// does not play. A recovery that was [just pressed](Self::just_pressed) stands there
    /// still.
    fn shown(&self, turn: Turn, now: Instant) -> [(SeatState, Option<Recovery>); 4] {
        Faction::ALL.map(|faction| {
            let card = self.seat_card(faction, turn, now);
            (card.state, card.shown)
        })
    }

    /// The recovery that the human pressed for `faction` a moment ago.
    fn just_pressed(&self, faction: Faction, now: Instant) -> Option<Recovery> {
        let (asked, at) = self.agents.as_ref()?.asked(faction)?;
        let recovery = match asked {
            Asked::HandOver => return None,
            Asked::StartFresh => Recovery::StartFresh,
            Asked::Wake => Recovery::Wake,
        };
        (now.saturating_duration_since(at) < DOUBLE_CLICK).then_some(recovery)
    }

    /// Do what was pressed, hear the agents and answer their sessions, and have the window
    /// show what is so then.
    fn frame(
        &mut self,
        play: &mut Play,
        ui: &mut Interface,
        pressed: Vec<Press>,
        settled: bool,
        waker: &Option<Waker>,
        now: Instant,
    ) {
        for press in pressed {
            let turn = play
                .session
                .as_ref()
                .map(|session| Turn::observed(&session.shared_observation()));
            if let Some(notice) = self.press(press, turn, ui, waker, now) {
                eprintln!("Faction seats: {}", notice.text);
                ui.notice = notice;
            }
            ui.dirty = true;
        }
        self.hear(ui);
        let Some(arrived) = self.transport.as_ref().map(Transport::take) else {
            return;
        };
        // What the human handed over takes none of their input from this frame on.
        show(self, play, ui, now);
        let mut sitting = Sitting { play, ui, settled };
        for incoming in arrived {
            let answers = self
                .host
                .receive(&incoming.line, incoming.reply, &mut sitting, now);
            send(answers);
        }
        send(self.host.poll(&mut sitting, Reply::hung_up, now));
        show(self, play, ui, now);
    }

    /// Where the table listens for the agents that it starts.
    #[cfg(test)]
    pub(super) fn socket(&self) -> std::path::PathBuf {
        self.agents.as_ref().unwrap().rooms().socket()
    }

    /// End every session, every client that the table started, and the socket.
    fn close(&mut self) {
        const REASON: &str = "The table closed.";
        if let Some(agents) = &mut self.agents {
            Faction::ALL.into_iter().for_each(|it| agents.give_up(it));
        }
        send(self.host.close(REASON));
        if let Some(transport) = self.transport.take() {
            transport.close();
        }
    }
}

impl Drop for FactionSeats {
    fn drop(&mut self) {
        self.close();
    }
}

/// Keep why the agent of `faction`, which stays handed over, does not play.
fn stays(ui: &mut Interface, faction: Faction, why: &Refused) {
    let text = format!("{}: {why}", faction.name());
    trouble(ui, faction, text, why.client_runs);
}

/// Keep what went wrong with `faction`'s agent for the human to read.
fn trouble(ui: &mut Interface, faction: Faction, text: String, client_runs: bool) {
    eprintln!("Faction seats: {text}");
    let trouble = notice::Trouble {
        faction,
        text,
        client_runs,
    };
    notice::keep_trouble(ui, trouble);
}

fn starting(client: Client, faction: Faction) -> notice::Notice {
    let (client, faction) = (client.title(), faction.name());
    notice::Notice::success(format!("{client} is starting to play {faction}."))
}

/// What wakes the window once there is news of an agent.
fn ringing(waker: &Option<Waker>) -> impl FnOnce() + Send + 'static {
    let waker = waker.clone();
    move || {
        if let Some(wake) = waker {
            wake();
        }
    }
}

fn send(answers: Vec<Answer<Reply>>) {
    for (reply, answer) in answers {
        reply.send(answer.to_string());
    }
}

fn unopened(refused: &Unopened) -> String {
    match refused {
        Unopened::Unclaimed(claim) if matches!(claim.cause(), Unclaimable::Answered) => {
            "Cannot start an agent: another running game has this match open, with agents of its own. Close it first.".into()
        }
        other => format!("Cannot start an agent: {other}"),
    }
}

/// The transport's own words: the table's end.
struct PlayerProtocol;

impl Protocol for PlayerProtocol {
    fn players(&self) -> &str {
        "Faction seats"
    }

    fn closed(&self) -> String {
        seats::closed("The table closed.").to_string()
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

    fn observation(&self) -> Arc<Observation> {
        self.session().shared_observation()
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
        let before = self.observation();
        match submit(self.play, self.ui, faction, revision, choice) {
            Ok(after) => {
                self.ui
                    .choice
                    .agent_decided(&before, &after, self.ui.plays(after.owner));
                transfer::sync_keyboard(
                    after.revision,
                    after.transfer.as_ref(),
                    after.owner,
                    self.ui,
                );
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
    let pressed = world.resource_scope(|world, mut ui: Mut<Interface>| {
        let host = &world.resource::<FactionSeats>().host;
        pressed(&mut ui, world.resource(), host)
    });
    let settled = holding(world).is_some_and(|holding| holding.is_empty());
    let waker = window_waker(world);
    world.resource_scope(|world, mut seats: Mut<FactionSeats>| {
        world.resource_scope(|world, mut play: Mut<Play>| {
            let mut ui = world.resource_mut::<Interface>();
            seats.frame(&mut play, &mut ui, pressed, settled, &waker, now);
        });
    });
}

/// What the human pressed in this frame: the seat controls, then F1 to F4, each as its card's
/// **Hand over** or **Take back**. The first asks nothing under the proclamation composer, whose page covers the cards.
fn pressed(ui: &mut Interface, keys: &ButtonInput<KeyCode>, host: &Host<Reply>) -> Vec<Press> {
    let mut pressed = std::mem::take(&mut ui.presses);
    for faction in Faction::ALL {
        if !keys.just_pressed(KEYS[faction.index()]) {
            continue;
        }
        pressed.push(if host.player(faction) == Player::Human {
            if ui.composer.is_open() {
                continue;
            }
            Press::Choose(faction)
        } else {
            Press::TakeBack(faction)
        });
    }
    pressed
}

/// Settle what the seats' states settle, and have the window show them.
fn show(seats: &mut FactionSeats, play: &Play, ui: &mut Interface, now: Instant) {
    let Some(session) = &play.session else {
        return;
    };
    let seen = session.shared_observation();
    let turn = Turn::observed(&seen);
    seats.settle_troubles(turn, ui, now);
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
    let shown = seats.shown(turn, now);
    let recoveries = shown.map(|(_, recovery)| recovery);
    if ui.recoveries != recoveries {
        ui.recoveries = recoveries;
        ui.dirty = true;
    }
    let states = shown.map(|(state, _)| state);
    if ui.seats != states {
        let played = ui.played();
        ui.seats = states;
        ui.dirty = true;
        if ui.played() != played {
            let played = ui.played();
            let reports =
                ui.untold
                    .seated(&seen, |revision| session.reports_since(revision), played);
            ui.editions.print(seen.current_card, reports);
        }
    }
    super::seat_cards::follow_recovery(ui);
    if ui.choosing.is_some_and(|faction| !ui.plays(faction)) {
        ui.choosing = None;
        ui.dirty = true;
    }
    transfer::sync_keyboard(seen.revision, seen.transfer.as_ref(), seen.owner, ui);
}

/// The table closes with the app, and its sessions are told before the app is gone.
pub(super) fn close(mut exits: MessageReader<AppExit>, mut seats: ResMut<FactionSeats>) {
    if exits.read().next().is_some() {
        seats.close();
    }
}

/// What holds an agent's choice, when an agent can make one.
fn holding(world: &mut World) -> Option<Vec<String>> {
    world.resource::<FactionSeats>().transport.as_ref()?;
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
    let ui = world.resource::<Interface>();
    let shows = |(faction, shown): (Faction, _)| {
        shown == (ui.seats[faction.index()], ui.recoveries[faction.index()])
    };
    let turn = Turn::observed(&session.shared_observation());
    let mut shown = Faction::ALL.into_iter().zip(seats.shown(turn, now));
    seats.transport.as_ref().is_some_and(Transport::waiting)
        || seats.agents.as_ref().is_some_and(Agents::has_news)
        || !shown.all(shows)
        || seats
            .host
            .due(turn, holding.is_empty(), Reply::hung_up, now)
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
    let seen = session.shared_observation();
    let turn = Turn::observed(&seen);
    let now = Instant::now();
    let factions: Vec<Value> = Faction::ALL
        .into_iter()
        .zip(seats.shown(turn, now))
        .map(|(faction, (state, recovery))| {
            let mut seat = json!(state);
            seat["offers"] = json!(recovery);
            seat["faction"] = json!(faction);
            seat["waits"] = json!(seats.host.waits(faction));
            seat["holds_choice"] = json!(seats.host.holds_choice(faction));
            let client = seats.agents.as_ref().and_then(|it| it.client(faction));
            seat["client"] = json!(client.map(Client::name));
            seat["client_runs"] = json!(seats.host.client_runs(faction));
            seat
        })
        .collect();
    let owner = seen.owner;
    let awaited =
        (turn.stands == Stands::Open && seats.host.player(owner) != Player::Human).then_some(owner);
    json!({
        "factions": factions,
        "awaits": awaited,
        "holding": holding,
    })
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::agent_clients::{Clients, Launch, Refused, Stopped};
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    /// What the clients of a computer do.
    #[derive(Clone, Copy)]
    pub(in crate::tabletop) enum Does {
        /// None may play.
        IsNotReady,
        /// The same, found out only once the attempt is given up.
        Waits,
        /// The client runs, and nothing comes from its session.
        IsSilent,
        /// Its session calls the table.
        Calls,
        /// Its session is in the middle of a turn, so it cannot be told anything.
        IsAtWork,
    }

    #[derive(Clone)]
    pub(in crate::tabletop) struct StandIn {
        does: Arc<Mutex<Does>>,
        /// The key of the last launch.
        key: Arc<Mutex<String>>,
        /// Held while nothing may become of it, as in the frame of a press.
        held: Arc<Mutex<()>>,
        /// Held by a test that wants `start` to wait before publishing its new launch key.
        hold_start: Arc<AtomicBool>,
        starts: Arc<AtomicUsize>,
        wakes: Arc<AtomicUsize>,
    }

    impl StandIn {
        /// The key of the last launch, once it has come to this.
        pub(in crate::tabletop) fn launched(&self) -> String {
            until(|| !self.key.lock().unwrap().is_empty());
            self.key.lock().unwrap().clone()
        }
        fn starts(&self) -> usize {
            self.starts.load(Ordering::SeqCst)
        }
        fn wakes(&self) -> usize {
            self.wakes.load(Ordering::SeqCst)
        }
        fn begin(&self) -> Does {
            drop(self.held.lock().unwrap());
            *self.does.lock().unwrap()
        }
        fn comes(&self, does: Does, stopped: Stopped) -> Result<(), Refused> {
            while matches!(does, Does::Waits) && !stopped() {
                std::thread::sleep(Duration::from_millis(1));
            }
            drop(self.held.lock().unwrap());
            match does {
                Does::Calls => Ok(()),
                _ => Err(Refused {
                    why: "Codex is not signed in.".into(),
                    remedy: "Sign it in.".into(),
                    client_runs: matches!(does, Does::IsSilent | Does::IsAtWork),
                }),
            }
        }
    }

    impl Clients for StandIn {
        fn clear(&self, _: &Rooms) {}
        fn start(&self, launch: &Launch, stopped: Stopped) -> Result<(), Refused> {
            while self.hold_start.load(Ordering::SeqCst) && !stopped() {
                std::thread::sleep(Duration::from_millis(1));
            }
            let does = self.begin();
            self.key.lock().unwrap().clone_from(&launch.key);
            self.starts.fetch_add(1, Ordering::SeqCst);
            self.comes(does, stopped)
        }
        fn wake(&self, _: &Launch, stopped: Stopped) -> Became {
            let does = self.begin();
            self.wakes.fetch_add(1, Ordering::SeqCst);
            match (does, self.comes(does, stopped)) {
                (Does::IsAtWork, Err(why)) => Became::AtWork(why),
                (_, came) => came.into(),
            }
        }
        fn end(&self, _: &Launch) {}
    }

    fn seats(dir: &Path, does: Does) -> FactionSeats {
        seats_with(dir, does).0
    }

    pub(in crate::tabletop) fn seats_with(dir: &Path, does: Does) -> (FactionSeats, StandIn) {
        let clients = StandIn {
            does: Arc::new(Mutex::new(does)),
            key: Arc::default(),
            held: Arc::default(),
            hold_start: Arc::default(),
            starts: Arc::new(AtomicUsize::new(0)),
            wakes: Arc::new(AtomicUsize::new(0)),
        };
        let rooms = Rooms {
            data: dir.join("data"),
            save: dir.join("match.json"),
        };
        let agents = Agents::new(rooms, Arc::new(clients.clone()));
        let seats = FactionSeats::with(Some(agents));
        (seats, clients)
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
    /// gives the faction back with the reason and the remedy. Its card then offers the same
    /// **Hand over** and nothing else.
    #[test]
    fn a_failed_prerequisite_gives_the_faction_back_with_its_remedy() {
        let dir = tempfile::tempdir().unwrap();
        let mut seats = seats(dir.path(), Does::IsNotReady);
        let mut ui = Interface::default();
        assert_eq!(
            seats.press(Press::Choose(PLAYED), None, &mut ui, &None, Instant::now()),
            None
        );
        assert_eq!(ui.choosing, Some(PLAYED));
        assert_eq!(seats.host.player(PLAYED), Player::Human);
        assert!(!dir.path().join("data").exists(), "nothing is prepared yet");

        let launch = Press::Launch(PLAYED, Client::Codex);
        let notice = seats
            .press(launch, None, &mut ui, &None, Instant::now())
            .unwrap();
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
        let offered = super::super::seat_cards::focusable(&ui);
        let card = format!("seat:{}:", PLAYED.slug());
        let mut offered = offered.iter().filter(|(name, _)| name.starts_with(&card));
        assert!(matches!(
            (offered.next(), offered.next()),
            (Some((_, Action::Seat(Press::Choose(PLAYED)))), None)
        ));
    }

    /// A client that runs and says nothing keeps the faction, which it may still play. The
    /// human reads what may be wrong, once.
    #[test]
    fn a_silent_client_keeps_the_faction_and_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let mut seats = seats(dir.path(), Does::IsSilent);
        let mut ui = Interface::default();
        seats.press(
            Press::Launch(PLAYED, Client::Codex),
            None,
            &mut ui,
            &None,
            Instant::now(),
        );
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
        let mut seats = seats(dir.path(), Does::IsNotReady);
        let mut ui = Interface::default();
        let fails = |seats: &mut FactionSeats, ui: &mut Interface, faction| {
            seats.press(
                Press::Launch(faction, Client::Codex),
                None,
                ui,
                &None,
                Instant::now(),
            );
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
        seats.press(
            Press::Choose(Faction::Directorio),
            None,
            &mut ui,
            &None,
            Instant::now(),
        );
        assert_eq!(troubles(&ui), both);
        let again = Press::Launch(Faction::Directorio, Client::ClaudeCode);
        seats.press(again, None, &mut ui, &None, Instant::now());
        assert_eq!(troubles(&ui), [why(Faction::Syndicate)]);
    }

    /// Write `request` to the agents' socket and wait until the table's transport has queued it.
    fn send_socket_request(seats: &FactionSeats, request: &Value) -> UnixStream {
        let mut call = UnixStream::connect(seats.socket()).unwrap();
        writeln!(call, "{request}").unwrap();
        until(|| seats.transport.as_ref().is_some_and(Transport::waiting));
        call
    }

    fn read_socket_answer(call: UnixStream) -> Value {
        let mut answer = String::new();
        BufReader::new(call).read_line(&mut answer).unwrap();
        serde_json::from_str(&answer).unwrap()
    }

    /// Connect a launch's `runs`, `sit`, and `observe` requests through `asks`.
    fn looks_through(
        mut asks: impl FnMut(&Value) -> UnixStream,
        key: &str,
    ) -> (UnixStream, String) {
        let runs = asks(&json!({"op": "runs", "key": key}));
        let sat = read_socket_answer(asks(&json!({"op": "sit", "key": key})));
        let player = sat["player"].as_str().unwrap().to_owned();
        read_socket_answer(asks(&json!({"op": "observe", "player": player})));
        (runs, player)
    }

    /// A running table, whose frames come when the test says, at the time it says.
    struct Evening {
        seats: FactionSeats,
        clients: StandIn,
        play: Play,
        ui: Interface,
        now: Instant,
        /// Count of `Agents::work` completions for work started after the transport opened.
        posted: Arc<AtomicUsize>,
        _dir: tempfile::TempDir,
    }

    impl Evening {
        /// The human plays every faction.
        fn begun(does: Does) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let (seats, clients) = seats_with(dir.path(), does);
            Self {
                seats,
                clients,
                play: test_play(dir.path().join("match.json")),
                ui: Interface::default(),
                now: Instant::now(),
                posted: Arc::default(),
                _dir: dir,
            }
        }
        /// The human plays every faction after applying `actions` from the opening position.
        fn after(does: Does, actions: &[&str]) -> Self {
            let mut evening = Self::begun(does);
            let session = evening.play.session.as_mut().unwrap();
            for action in actions {
                let seen = session.observe();
                let id = format!("{}:{action}", seen.revision);
                session.submit(seen.owner, seen.revision, &id).unwrap();
            }
            evening
        }
        /// 26July, whose decision is the first of the match, is handed to Codex.
        fn handed_over(does: Does) -> Self {
            let mut evening = Self::begun(does);
            evening.press(Press::Launch(PLAYED, Client::Codex));
            evening.news();
            evening
        }
        fn frame(&mut self, pressed: Vec<Press>) {
            // Once the transport is open, a waker passed here reaches only `Agents::start` /
            // `Agents::wake` (never `Transport::open`), so it counts mailbox posts alone.
            let waker = self.seats.transport.is_some().then(|| -> Waker {
                let posted = Arc::clone(&self.posted);
                Arc::new(move || {
                    posted.fetch_add(1, Ordering::SeqCst);
                })
            });
            let (play, ui) = (&mut self.play, &mut self.ui);
            self.seats.frame(play, ui, pressed, true, &waker, self.now);
        }
        /// The agent has looked at the table, and its client is lost.
        fn lost() -> Self {
            let mut evening = Self::handed_over(Does::Calls);
            let key = evening.key();
            let (runs, _) = evening.looks(&key);
            drop(runs);
            until(|| {
                evening.frame(vec![]);
                evening.card().0 == SeatState::Gone
            });
            evening
        }
        fn press(&mut self, press: Press) {
            let held = Arc::clone(&self.clients.held);
            let _held = held.lock().unwrap();
            self.frame(vec![press]);
        }
        /// Click the place of the first button on `faction`'s card.
        fn click_of(&mut self, faction: Faction) {
            let card = format!("seat:{}:", faction.slug());
            let first = super::super::seat_cards::focusable(&self.ui)
                .into_iter()
                .find(|(name, _)| name.starts_with(&card));
            let Some((_, Action::Seat(press))) = first else {
                panic!("a card with no button")
            };
            self.press(press);
        }
        /// Click the place of the first button on 26July's card.
        fn click(&mut self) {
            self.click_of(PLAYED);
        }
        /// Press Enter on the control that has keyboard focus, as [`choice::keys`] does.
        fn enter(&mut self) {
            use super::super::seat_cards::{focus_after, focusable};
            let stops = focusable(&self.ui).into_iter();
            let mut focused = stops.filter(|(name, _)| self.focus() == Some(name));
            let Some((_, Action::Seat(press))) = focused.next() else {
                panic!("focus on no control: {:?}", self.focus())
            };
            if let Some(next) = focus_after(press) {
                self.ui.choice.focus = Some(next);
            }
            self.press(press);
        }
        fn focus(&self) -> Option<&str> {
            self.ui.choice.focus.as_deref()
        }
        /// Focus `control` and press Enter when `via_enter` is true; otherwise click `faction`'s first button.
        fn activate(&mut self, faction: Faction, control: &str, via_enter: bool) {
            if via_enter {
                self.ui.choice.focus = Some(control.into());
                self.enter();
            } else {
                self.click_of(faction);
            }
        }
        /// Press Enter on the current focus when `via_enter` is true; otherwise click `faction`'s first button.
        fn reactivate(&mut self, faction: Faction, via_enter: bool) {
            if via_enter {
                self.enter();
            } else {
                self.click_of(faction);
            }
        }
        fn asked(&self, faction: Faction) -> Option<(Asked, Instant)> {
            self.seats.agents.as_ref().unwrap().asked(faction)
        }
        fn client(&self, faction: Faction) -> Option<Client> {
            self.seats.agents.as_ref().unwrap().client(faction)
        }
        fn clear_notice(&mut self) {
            self.ui.notice = notice::Notice::default();
        }
        /// Switch the session to a two-card end of deck (card 23 and preview card 17)
        /// so passing and advancing through both ends the match.
        fn load_final_cards(&mut self) {
            self.play.session = Some(
                Session::create_from(
                    &self.play.options.save.with_file_name("last-card.json"),
                    crate::Start {
                        current_card: 23,
                        draw_deck: vec![17],
                        ..crate::Start::standard(1)
                    },
                )
                .unwrap(),
            );
        }
        /// Play the match to its end on the session without running a frame.
        fn end_match_without_refresh(&mut self) {
            let session = self.play.session.as_mut().unwrap();
            while !session.observe().ended {
                let seen = session.observe();
                let over = |it: &&Choice| it.turns_the_card() || it.action().ends_with("pass");
                let choice = seen.choices.iter().find(over).unwrap();
                let (owner, id) = (choice.owner, choice.id.clone());
                session.submit(owner, seen.revision, &id).unwrap();
            }
        }
        /// Play the match to its end, whoever holds the seats.
        fn plays_to_the_end(&mut self) {
            self.end_match_without_refresh();
            self.frame(vec![]);
        }
        fn pass(&mut self, seconds: u64) {
            self.now += Duration::from_secs(seconds);
            self.frame(vec![]);
        }
        /// The frame that hears what became of what was last asked.
        fn news(&mut self) {
            until(|| self.seats.agents.as_ref().unwrap().has_live_news());
            self.frame(vec![]);
        }
        fn posted(&self) -> usize {
            self.posted.load(Ordering::SeqCst)
        }
        /// Wait until `target` completions of work started after the transport opened have
        /// reached `Agents`'s mailbox, then run a frame to drain them.
        fn drain_posted(&mut self, target: usize) {
            until(|| self.posted() >= target);
            self.frame(vec![]);
        }
        fn does(&self, does: Does) {
            *self.clients.does.lock().unwrap() = does;
        }
        fn key(&self) -> String {
            self.clients.key.lock().unwrap().clone()
        }
        /// Ask the table at the agents' socket, and leave the request open.
        fn asks(&mut self, request: &Value) -> UnixStream {
            let call = send_socket_request(&self.seats, request);
            self.frame(vec![]);
            call
        }
        fn answered(&mut self, request: &Value) -> Value {
            let call = self.asks(request);
            read_socket_answer(call)
        }
        /// The launch with this key runs, and its session looks at the table: its client's
        /// open request, and the session's identity.
        fn looks(&mut self, key: &str) -> (UnixStream, String) {
            looks_through(|req| self.asks(req), key)
        }
        /// What `faction`'s card says and offers.
        fn card_of(&self, faction: Faction) -> (SeatState, Option<Recovery>) {
            let seat = faction.index();
            (self.ui.seats[seat], self.ui.recoveries[seat])
        }
        /// What 26July's card says and offers.
        fn card(&self) -> (SeatState, Option<Recovery>) {
            self.card_of(PLAYED)
        }
        fn troubles(&self) -> Vec<&str> {
            troubles(&self.ui)
        }
        /// The decision is 26July's, and nobody made it.
        fn is_undecided(&self) -> bool {
            let seen = self.play.session.as_ref().unwrap().observe();
            (seen.owner, seen.revision) == (PLAYED, 0)
        }
    }

    const SIGNED_OUT: &str = "26July: Codex is not signed in. Sign it in.";

    /// A silent agent's client still runs, so its session may look at the table after all.
    /// Until then the card says that it is silent.
    #[test]
    fn nothing_is_wrong_with_a_silent_agent_that_looks_after_all() {
        let mut evening = Evening::handed_over(Does::IsSilent);
        assert_eq!(evening.troubles(), [SIGNED_OUT]);
        let silent = SeatState::Silent { minutes: 1 };
        assert_eq!(evening.card(), (silent, Some(Recovery::Wake)));
        let key = evening.key();
        let _kept = evening.looks(&key);
        assert_eq!(evening.card(), (SeatState::Thinking, None));
        assert_eq!(evening.troubles(), [""; 0]);
    }

    /// What was wrong with a client that ran is not said of one that has ended.
    #[test]
    fn a_silent_client_that_ends_is_gone_and_not_said_to_run() {
        let mut evening = Evening::handed_over(Does::IsSilent);
        let key = evening.key();
        let runs = evening.asks(&json!({"op": "runs", "key": key}));
        assert_eq!(evening.troubles(), [SIGNED_OUT]);
        drop(runs);
        until(|| {
            evening.frame(vec![]);
            evening.card() == (SeatState::Gone, Some(Recovery::StartFresh))
        });
        assert_eq!(evening.troubles(), [""; 0]);
        assert_eq!(evening.seats.host.player(PLAYED), Player::Nobody);
    }

    /// The human's course with an agent that stops at its decision: **Wake**, then **Start
    /// fresh**. The faction is theirs at no moment, and nothing decides for it.
    #[test]
    fn a_stalled_agent_is_woken_and_then_replaced_with_its_decision_open() {
        let mut evening = Evening::handed_over(Does::Calls);
        let key = evening.key();
        let (runs, player) = evening.looks(&key);
        assert_eq!(evening.card(), (SeatState::Thinking, None));
        // A card that offers nothing takes no press meant for another moment.
        evening.press(Press::StartFresh(PLAYED));
        assert_eq!(evening.key(), key);

        evening.pass(180);
        let silent = SeatState::Silent { minutes: 3 };
        assert_eq!(evening.card(), (silent, Some(Recovery::Wake)));
        evening.does(Does::IsSilent);
        evening.press(Press::Wake(PLAYED));
        evening.news();
        evening.pass(1);
        assert_eq!(evening.card(), (silent, Some(Recovery::StartFresh)));
        assert_eq!(evening.troubles(), [SIGNED_OUT]);

        evening.does(Does::Calls);
        evening.press(Press::StartFresh(PLAYED));
        assert_eq!(evening.card().0, SeatState::Starting);
        assert_eq!(evening.troubles(), [""; 0]);
        assert_eq!(evening.seats.host.player(PLAYED), Player::Nobody);
        let mut closed = String::new();
        BufReader::new(runs).read_line(&mut closed).unwrap();
        assert!(closed.contains("closed"), "{closed}");
        evening.news();
        evening.pass(1);
        let fresh = evening.key();
        assert_ne!(fresh, key);
        let _kept = evening.looks(&fresh);
        let late = evening.answered(&json!({"op": "observe", "player": player}));
        assert_eq!(late["status"], "closed", "{late}");
        assert_eq!(evening.card(), (SeatState::Thinking, None));
        assert!(evening.is_undecided());
    }

    /// A session that was told to go on and looks at the table plays on. When it stops
    /// another time, it can be woken another time.
    #[test]
    fn an_agent_that_goes_on_can_be_woken_again() {
        let mut evening = Evening::handed_over(Does::Calls);
        let key = evening.key();
        let (_runs, player) = evening.looks(&key);
        evening.pass(60);
        evening.does(Does::Waits);
        evening.press(Press::Wake(PLAYED));
        evening.pass(1);
        assert_eq!(
            evening.card(),
            (SeatState::Waking, Some(Recovery::StartFresh))
        );
        evening.answered(&json!({"op": "observe", "player": player}));
        assert_eq!(evening.card(), (SeatState::Thinking, None));
        evening.pass(60);
        let silent = SeatState::Silent { minutes: 1 };
        assert_eq!(evening.card(), (silent, Some(Recovery::Wake)));
        assert_eq!(evening.troubles(), [""; 0]);
    }

    /// A double click is one press: what it is on stays in its place for a moment. Otherwise
    /// its second half would end the session that is being woken, or take the faction back.
    #[test]
    fn a_double_click_on_a_recovery_is_one_press() {
        let mut evening = Evening::handed_over(Does::Calls);
        let key = evening.key();
        let _kept = evening.looks(&key);
        evening.pass(60);
        evening.does(Does::Waits);
        evening.click();
        evening.click();
        assert_eq!(evening.card(), (SeatState::Waking, Some(Recovery::Wake)));
        evening.pass(1);
        let waking = (SeatState::Waking, Some(Recovery::StartFresh));
        assert_eq!(evening.card(), waking);
        evening.click();
        evening.click();
        let starting = (SeatState::Starting, Some(Recovery::StartFresh));
        assert_eq!(evening.card(), starting);
        assert_eq!(evening.seats.host.player(PLAYED), Player::Nobody);
        evening.pass(1);
        assert_eq!(evening.card(), (SeatState::Starting, None));
        evening.click();
        assert_eq!(evening.card(), (SeatState::Human, None));
    }

    /// So is a double Enter. Focus is always on a control that is there, and follows the
    /// recovery to what takes its place.
    #[test]
    fn a_double_enter_on_a_recovery_is_one_press() {
        let mut evening = Evening::handed_over(Does::Calls);
        let key = evening.key();
        let _kept = evening.looks(&key);
        evening.pass(60);
        evening.does(Does::IsAtWork);
        evening.ui.choice.focus = Some("seat:26july:wake".into());
        evening.enter();
        evening.enter();
        assert_eq!(evening.focus(), Some("seat:26july:wake"));
        until(|| {
            evening.frame(vec![]);
            !evening.troubles().is_empty()
        });
        evening.pass(1);
        assert_eq!(evening.focus(), Some("seat:26july:wake"));
        evening.does(Does::Waits);
        evening.enter();
        evening.pass(1);
        assert_eq!(evening.card().0, SeatState::Waking);
        assert_eq!(evening.focus(), Some("seat:26july:start-fresh"));
        evening.enter();
        evening.enter();
        assert_eq!(evening.card().0, SeatState::Starting);
        evening.pass(1);
        assert_eq!(evening.focus(), Some("seat:26july:take-back"));
        evening.enter();
        assert_eq!(evening.card().0, SeatState::Human);
        assert_eq!(evening.focus(), Some("seat:26july:hand-over"));
    }

    /// A session in the middle of a turn was told nothing, so it can be woken later.
    #[test]
    fn an_agent_that_was_at_work_can_still_be_woken() {
        let mut evening = Evening::handed_over(Does::Calls);
        let key = evening.key();
        let _kept = evening.looks(&key);
        evening.pass(60);
        evening.does(Does::IsAtWork);
        evening.press(Press::Wake(PLAYED));
        evening.news();
        evening.pass(60);
        let silent = SeatState::Silent { minutes: 2 };
        assert_eq!(evening.card(), (silent, Some(Recovery::Wake)));
        assert_eq!(evening.troubles().len(), 1);
    }

    /// Once the match has ended there is nothing to recover an agent for, whether its client
    /// runs or not.
    #[test]
    fn nothing_is_recovered_at_a_match_that_has_ended() {
        for lost in [false, true] {
            let mut evening = match lost {
                false => Evening::handed_over(Does::IsSilent),
                true => Evening::lost(),
            };
            if lost {
                evening.does(Does::IsNotReady);
                evening.press(Press::StartFresh(PLAYED));
                evening.news();
                evening.pass(1);
            }
            assert!(evening.card().1.is_some());
            assert_eq!(evening.troubles().len(), 1);
            evening.load_final_cards();
            evening.plays_to_the_end();
            assert_eq!(evening.card().1, None);
            assert_eq!(evening.troubles(), [""; 0]);
        }
    }

    /// The client is lost and a fresh one may not play: the reason is there to read, the
    /// faction stays handed over, and **Take back** works from there.
    #[test]
    fn a_refused_fresh_start_makes_no_move_and_changes_no_player() {
        let mut evening = Evening::lost();
        let gone = (SeatState::Gone, Some(Recovery::StartFresh));
        evening.does(Does::IsNotReady);
        for _ in 0..2 {
            evening.press(Press::StartFresh(PLAYED));
            evening.news();
            evening.pass(1);
            assert_eq!(evening.troubles(), [SIGNED_OUT]);
            assert_eq!(evening.card(), gone);
            assert_eq!(evening.seats.host.player(PLAYED), Player::Nobody);
        }
        let client = evening.seats.agents.as_ref().unwrap().client(PLAYED);
        assert_eq!(client, Some(Client::Codex));
        evening.press(Press::TakeBack(PLAYED));
        assert_eq!(evening.card(), (SeatState::Human, None));
        assert_eq!(evening.troubles(), [""; 0]);
        assert!(evening.is_undecided());
    }

    /// **Take back** works while the agent is being woken and while a fresh one starts, and
    /// nothing is heard of either afterwards.
    #[test]
    fn a_faction_is_taken_back_in_the_middle_of_its_recovery() {
        for fresh in [false, true] {
            let mut evening = Evening::handed_over(Does::Calls);
            let key = evening.key();
            let _kept = evening.looks(&key);
            evening.pass(60);
            evening.does(Does::Waits);
            let before = evening.posted();
            let cancelled = if fresh { 2 } else { 1 };
            evening.press(Press::Wake(PLAYED));
            if fresh {
                evening.pass(1);
                evening.press(Press::StartFresh(PLAYED));
                assert_eq!(evening.card().0, SeatState::Starting);
            }
            evening.press(Press::TakeBack(PLAYED));
            assert_eq!(evening.card(), (SeatState::Human, None));
            evening.drain_posted(before + cancelled);
            assert!(!evening.seats.agents.as_ref().unwrap().has_news());
            assert_eq!(evening.card(), (SeatState::Human, None));
            assert_eq!(evening.troubles(), [""; 0]);
            assert!(evening.is_undecided());
        }
    }

    /// A start that is taken back tells nothing later, and leaves the faction the human's.
    #[test]
    fn a_start_that_is_taken_back_is_not_heard_of_again() {
        let dir = tempfile::tempdir().unwrap();
        let mut seats = seats(dir.path(), Does::Waits);
        let mut ui = Interface::default();
        seats.press(
            Press::Launch(PLAYED, Client::ClaudeCode),
            None,
            &mut ui,
            &None,
            Instant::now(),
        );
        seats.press(
            Press::TakeBack(PLAYED),
            None,
            &mut ui,
            &None,
            Instant::now(),
        );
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
        let (mut first, mut second) = (
            seats(dir.path(), Does::Waits),
            seats(dir.path(), Does::Waits),
        );
        let mut ui = Interface::default();
        let launch = Press::Launch(PLAYED, Client::Codex);
        first.press(launch, None, &mut ui, &None, Instant::now());
        assert_eq!(
            second.press(launch, None, &mut ui, &None, Instant::now()),
            None
        );
        let told = troubles(&ui);
        assert_eq!(told.len(), 1);
        assert!(told[0].starts_with("26July is still yours. "), "{told:?}");
        assert!(told[0].contains("another running game"), "{told:?}");
        assert_eq!(second.host.player(PLAYED), Player::Human);
        assert_eq!(first.host.player(PLAYED), Player::Nobody);
    }

    /// The places of a card's two buttons and of the strip's, as `atlas-seats.figcraft` has
    /// them: left, top, width and height. The panel's commit covers the strip's middle.
    const FIRST: [f32; 4] = [22., 130., 190., 48.];
    const SECOND: [f32; 4] = [226., 130., 170., 48.];
    const STRIP: [f32; 4] = [3545., 1453., 164., 60.];
    /// A synthetic top-band click rectangle used in tests to activate the pending tab's Open.
    const TOP_BAND: [f32; 4] = [1400., 30., 120., 40.];

    /// An evening whose input goes the way of the app's: a click through [`click`], a key
    /// through [`double_press::keys`] and the panel's and the transfer modal's systems, and
    /// then the seats' frame. The half second after a press lasts, however slow the computer,
    /// until the test [waits](Self::waits).
    struct Screen {
        app: App,
        seats: FactionSeats,
        clients: StandIn,
        now: Instant,
        _dir: tempfile::TempDir,
    }

    impl Screen {
        fn of(evening: Evening) -> Self {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .add_message::<AppExit>()
                .insert_resource(evening.play)
                .insert_resource(evening.ui)
                .init_resource::<die::Roll>()
                .init_resource::<highlights::Targeting>()
                .init_resource::<popover::Popover>()
                .init_resource::<piles::Advance>()
                .init_resource::<ButtonInput<KeyCode>>()
                .add_systems(
                    Update,
                    (double_press::keys, choice::keys, transfer::keys).chain(),
                );
            let mut screen = Self {
                app,
                seats: evening.seats,
                clients: evening.clients,
                now: evening.now,
                _dir: evening._dir,
            };
            screen.frame();
            screen
        }
        fn ui(&self) -> &Interface {
            self.app.world().resource()
        }
        fn client(&self) -> Option<Client> {
            self.seats.agents.as_ref().unwrap().client(PLAYED)
        }
        fn card(&self) -> (SeatState, Option<Recovery>) {
            let seat = PLAYED.index();
            (self.ui().seats[seat], self.ui().recoveries[seat])
        }
        fn launch_key(&self) -> String {
            self.clients.key.lock().unwrap().clone()
        }
        fn advance(&mut self, duration: Duration) {
            self.now += duration;
        }
        fn clear_notice(&mut self) {
            self.app.world_mut().resource_mut::<Interface>().notice = notice::Notice::default();
        }
        fn activate(&mut self, name: &str, place: [f32; 4], via_enter: bool) {
            if via_enter {
                self.enter(name);
            } else {
                self.click(name, place);
            }
        }
        fn focus_and_activate(&mut self, name: &str, place: [f32; 4], via_enter: bool) {
            if via_enter {
                self.focus(name);
            }
            self.activate(name, place, via_enter);
        }
        fn news(&mut self) {
            until(|| self.seats.agents.as_ref().unwrap().has_live_news());
            self.frame();
        }
        fn asks(&mut self, request: &Value) -> UnixStream {
            let call = send_socket_request(&self.seats, request);
            self.frame();
            call
        }
        fn answered(&mut self, request: &Value) -> Value {
            let call = self.asks(request);
            read_socket_answer(call)
        }
        fn looks(&mut self, key: &str) -> (UnixStream, String) {
            looks_through(|req| self.asks(req), key)
        }
        fn frame(&mut self) {
            self.app.update();
            let seats = &mut self.seats;
            let now = self.now;
            let world = self.app.world_mut();
            world.resource_scope(|world, mut play: Mut<Play>| {
                world.resource_scope(|world, mut ui: Mut<Interface>| {
                    let pressed = pressed(&mut ui, world.resource(), &seats.host);
                    if let Some(press) = &mut ui.seat_press {
                        press.hold();
                    }
                    seats.frame(&mut play, &mut ui, pressed, true, &None, now);
                });
            });
        }
        /// Let the half second after a press go by.
        fn waits(&mut self) {
            let mut ui = self.app.world_mut().resource_mut::<Interface>();
            ui.seat_press.as_mut().unwrap().end();
        }
        fn revision(&self) -> u64 {
            self.app.world().resource::<Play>().observe().revision
        }
        fn observe(&self) -> Observation {
            self.app
                .world()
                .resource::<Play>()
                .observe()
                .as_ref()
                .clone()
        }
        fn marked(&self) -> focus_mark::Marked {
            let world = self.app.world();
            let view = world.resource::<Play>().observe();
            focus_mark::marked(
                &view,
                self.ui(),
                world.resource(),
                world.resource(),
                world.resource(),
                false,
            )
        }
        fn transfer_has_keyboard(&self) -> bool {
            let view = self.observe();
            transfer::has_keyboard(view.transfer.as_ref(), view.owner, self.ui())
        }
        /// What the control `name` does, which the window offers now.
        fn offered(&self, name: &str) -> Action {
            let world = self.app.world();
            let view = world.resource::<Play>().observe();
            let mut offered =
                choice::focusable(&view, self.ui(), world.resource(), world.resource(), false)
                    .into_iter();
            let Some((_, action)) = offered.find(|(it, _)| it == name) else {
                panic!("{name} is not offered")
            };
            action
        }
        /// Click the middle of the control `name`, which stands at the place given.
        fn click(&mut self, name: &str, place: [f32; 4]) {
            let action = self.offered(name);
            self.click_on(name, action, place);
        }
        fn click_on(&mut self, name: &str, action: Action, [left, top, width, height]: [f32; 4]) {
            let control = Control {
                name: name.into(),
                choice: false,
                action,
            };
            let middle = Vec2::new(left + width / 2., top + height / 2.);
            let node = ComputedNode {
                size: Vec2::new(width, height),
                inverse_scale_factor: 1.,
                ..default()
            };
            let world = self.app.world_mut();
            let entity = world
                .spawn((control, node, UiGlobalTransform::from_translation(middle)))
                .observe(click)
                .id();
            world.trigger(super::super::primary_click(entity, middle));
            world.despawn(entity);
            self.frame();
        }
        /// Press a key, and let it go.
        fn key(&mut self, key: KeyCode) {
            let mut keys = ButtonInput::default();
            keys.press(key);
            self.app.insert_resource(keys);
            self.frame();
            self.app.insert_resource(ButtonInput::<KeyCode>::default());
        }
        /// Press Enter on the control `name`, which has keyboard focus.
        fn enter(&mut self, name: &str) {
            self.offered(name);
            assert_eq!(self.ui().choice.focus.as_deref(), Some(name));
            self.key(KeyCode::Enter);
        }
        /// Give keyboard focus to the control `name`, as Tab does in the end.
        fn focus(&mut self, name: &str) {
            self.offered(name);
            let mut ui = self.app.world_mut().resource_mut::<Interface>();
            ui.choice.focus = Some(name.into());
        }
        /// Press `Tab` until keyboard focus lands on `name`.
        fn tab_to(&mut self, name: &str) {
            for _ in 0..80 {
                if self.ui().choice.focus.as_deref() == Some(name) {
                    return;
                }
                self.key(KeyCode::Tab);
            }
            panic!(
                "Tab did not reach {name}; focus is {:?}",
                self.ui().choice.focus
            );
        }
        /// Read and put away any due edition after an agent decision, as the table requires
        /// before the human submits a decision (#208).
        fn read_edition(&mut self) {
            let mut ui = self.app.world_mut().resource_mut::<Interface>();
            while ui.editions.due() {
                ui.editions.open_next();
                ui.editions.put_away();
            }
        }
        /// Submit an agent choice through the real agent socket and hear it in a frame.
        fn agent_choose(&mut self, player: &str, action: &str) -> Value {
            let rev = self.revision();
            let request = json!({
                "op": "choose",
                "player": player,
                "revision": rev,
                "id": format!("{rev}:{action}"),
            });
            self.answered(&request)
        }
    }

    /// An all-human screen after applying `actions` from the opening position.
    fn all_human(actions: &[&str]) -> Screen {
        Screen::of(Evening::after(Does::Waits, actions))
    }

    /// #856: a double click on a card's control is one press. The control that takes its place
    /// is there at once, and takes a click half a second later.
    #[test]
    fn a_double_click_on_a_card_is_one_press() {
        let mut screen = Screen::of(Evening::begun(Does::Waits));
        screen.click("seat:26july:hand-over", FIRST);
        screen.click("seat:26july:claude", FIRST);
        assert_eq!(screen.client(), None);
        assert_eq!(screen.ui().choosing, Some(PLAYED));
        screen.waits();
        screen.click("seat:26july:claude", FIRST);
        screen.click("seat:26july:take-back", FIRST);
        assert_eq!(screen.client(), Some(Client::ClaudeCode));
        screen.waits();
        screen.click("seat:26july:take-back", FIRST);
        assert!(screen.ui().plays(PLAYED));
        screen.click("seat:26july:hand-over", FIRST);
        assert_eq!(screen.ui().choosing, None);
    }

    /// So is a double Enter, whose second half finds focus on another control. **Codex** is
    /// not in **Take back**'s place, but focus goes from one to the other.
    #[test]
    fn a_double_enter_on_a_card_is_one_press() {
        let mut screen = Screen::of(Evening::begun(Does::Waits));
        screen.focus("seat:26july:hand-over");
        screen.enter("seat:26july:hand-over");
        screen.enter("seat:26july:claude");
        assert_eq!(screen.client(), None);
        assert_eq!(screen.ui().choosing, Some(PLAYED));
        screen.waits();
        screen.enter("seat:26july:claude");
        screen.enter("seat:26july:take-back");
        assert_eq!(screen.client(), Some(Client::ClaudeCode));
        screen.waits();
        screen.enter("seat:26july:take-back");
        assert!(screen.ui().plays(PLAYED));
        screen.enter("seat:26july:hand-over");
        assert_eq!(screen.ui().choosing, None);
        screen.waits();
        screen.enter("seat:26july:hand-over");
        // Whoever goes on to another control means the next Enter.
        screen.key(KeyCode::Tab);
        screen.enter("seat:26july:codex");
        screen.enter("seat:26july:take-back");
        assert_eq!(screen.client(), Some(Client::Codex));
    }

    /// F1 to F4 are the cards' **Hand over** and **Take back**. The first asks which agent is
    /// to play, and hands nothing over until one is chosen.
    #[test]
    fn a_key_asks_which_agent_is_to_play_as_its_card_does() {
        let mut screen = Screen::of(Evening::begun(Does::Waits));
        let key = KEYS[PLAYED.index()];
        screen.key(key);
        assert!(screen.ui().plays(PLAYED));
        assert_eq!(screen.ui().choosing, Some(PLAYED));
        assert!(screen.seats.transport.is_none(), "nobody may come yet");
        screen.enter("seat:26july:claude");
        assert_eq!(screen.client(), Some(Client::ClaudeCode));
        screen.key(key);
        assert!(screen.ui().plays(PLAYED));
        assert_eq!(screen.client(), None);
    }

    /// A card's question has the keyboard over the transfer modal: what answers it or puts it
    /// away decides nothing about the transfer, whose own keys go on once it is gone.
    #[test]
    fn a_question_over_the_transfer_modal_has_the_keyboard() {
        use Faction::{Directorio, Government};
        let mut screen = held(&["terror", "transfer"], Government);
        let revision = screen.revision();
        let key = KEYS[Directorio.index()];
        screen.key(key);
        assert_eq!(screen.ui().choosing, Some(Directorio));
        screen.key(KeyCode::Escape);
        assert_eq!(screen.ui().choosing, None);
        assert_eq!(screen.revision(), revision, "the transfer is still open");
        screen.key(key);
        for next in ["seat:directorio:codex", "seat:directorio:claude"] {
            screen.key(KeyCode::Tab);
            assert_eq!(screen.ui().choice.focus.as_deref(), Some(next));
        }
        screen.enter("seat:directorio:claude");
        let agents = screen.seats.agents.as_ref().unwrap();
        assert_eq!(agents.client(Directorio), Some(Client::ClaudeCode));
        assert_eq!(screen.revision(), revision, "the transfer is still open");
        screen.waits();
        screen.key(KeyCode::Escape);
        assert_eq!(screen.revision(), revision + 1, "the modal's own Escape");
    }

    /// So has one that a click asked. A click on the modal puts it away, and the modal has the
    /// keyboard again; a click on an answer leaves no focus on what the click was not on.
    #[test]
    fn a_click_on_the_transfer_modal_takes_the_keyboard_back_from_a_question() {
        let mut screen = held(&["terror", "transfer"], Faction::Government);
        let revision = screen.revision();
        for _ in 0..2 {
            screen.click("seat:directorio:hand-over", FIRST);
            screen.waits();
            assert_eq!(
                screen.ui().choice.focus.as_deref(),
                Some("seat:directorio:claude")
            );
            screen.key(KeyCode::Escape);
            assert_eq!(screen.ui().choosing, None);
            assert_eq!(screen.revision(), revision, "the transfer is still open");
            screen.waits();
        }
        screen.click("seat:directorio:hand-over", FIRST);
        screen.waits();
        let field = Action::Transfer(transfer::Input::Field);
        screen.click_on(transfer::FIELD, field, SECOND);
        assert_eq!(screen.ui().choosing, None);
        screen.key(KeyCode::Digit1);
        assert_eq!(screen.ui().transfer.amount(), 1);
        screen.waits();
        screen.click("seat:directorio:hand-over", FIRST);
        screen.waits();
        screen.click("seat:directorio:codex", SECOND);
        assert_eq!(screen.ui().choice.focus, None);
        assert_eq!(screen.revision(), revision, "the transfer is still open");
    }

    /// #872: reopening a pending Transfer request while a card asks **Choose its agent**
    /// puts the question away, keeps the requested (or typed) amount and hands the keyboard
    /// and focus mark cleanly to the transfer modal.
    #[test]
    fn reopening_a_transfer_request_puts_away_an_open_seat_question() {
        use Faction::Directorio;
        for (via_key, typed) in [(false, None), (true, None), (false, Some(KeyCode::Digit2))] {
            let mut screen = all_human(&["terror", "transfer", "ask:3:3"]);
            let expected = if let Some(digit) = typed {
                screen.key(KeyCode::Backspace);
                screen.key(digit);
                assert_eq!(screen.ui().transfer.amount(), 2);
                2
            } else {
                3
            };
            screen.key(KeyCode::Escape); // Wait
            let rev = screen.revision();
            if via_key {
                screen.key(KEYS[Directorio.index()]);
            } else {
                screen.click("seat:directorio:hand-over", FIRST);
            }
            assert_eq!(screen.ui().choosing, Some(Directorio));
            assert_eq!(
                screen.marked(),
                focus_mark::Marked {
                    pressed: Some(focus_mark::Target::Control("seat:directorio:claude".into())),
                    field: false,
                }
            );

            screen.click(&format!("{rev}:reopen"), TOP_BAND);
            assert_eq!(screen.revision(), rev + 1);
            assert_eq!(
                screen.ui().choosing,
                None,
                "Open dismisses the seat question (via_key={via_key}, typed={typed:?})"
            );
            assert!(screen.transfer_has_keyboard());
            assert_eq!(screen.ui().transfer.amount(), expected);
            assert_eq!(
                screen.marked(),
                focus_mark::Marked {
                    pressed: Some(focus_mark::Target::Primary),
                    field: false,
                }
            );
            assert_eq!(
                transfer::pressed(&screen.observe(), screen.ui(), false),
                transfer::Pressed::Primary(format!("{}:authorize:{expected}", rev + 1))
            );

            // Tab moves inside the transfer modal with no seat question showing.
            screen.key(KeyCode::Tab);
            assert_eq!(screen.ui().choosing, None);
            assert_eq!(screen.ui().transfer.focus.as_deref(), Some(transfer::FIELD));
            assert_eq!(
                screen.marked(),
                focus_mark::Marked {
                    pressed: Some(focus_mark::Target::Primary),
                    field: true,
                }
            );

            // A single Escape returns the request to Wait with no seat question showing.
            screen.key(KeyCode::Escape);
            assert_eq!(screen.revision(), rev + 2);
            assert_eq!(screen.ui().choosing, None);
            assert!(!screen.transfer_has_keyboard());
        }
    }

    /// #872: reopening via keyboard (`Tab` + `Enter`/`Space`) and opening a new Resource
    /// transfer (`transfer` or `executor:transfer`) by click or keyboard also put away an
    /// open seat question without double-submitting into the modal.
    #[test]
    fn opening_or_reopening_a_transfer_by_keyboard_or_panel_puts_away_a_seat_question() {
        use Faction::Directorio;
        // 1. Keyboard Enter and Space on `<rev>:reopen` while a seat question is open.
        for activate in [KeyCode::Enter, KeyCode::Space] {
            let mut screen = all_human(&["terror", "transfer", "ask:3:3", "wait"]);
            let rev = screen.revision();
            screen.key(KEYS[Directorio.index()]);
            assert_eq!(screen.ui().choosing, Some(Directorio));
            let reopen = format!("{rev}:reopen");
            screen.tab_to(&reopen);
            screen.key(activate);
            assert_eq!(
                screen.revision(),
                rev + 1,
                "single {activate:?} reopens without authorizing"
            );
            assert_eq!(screen.ui().choosing, None);
            assert!(screen.transfer_has_keyboard());
            assert_eq!(screen.ui().transfer.amount(), 3);
            assert_eq!(
                screen.marked(),
                focus_mark::Marked {
                    pressed: Some(focus_mark::Target::Primary),
                    field: false,
                }
            );
        }

        // 2. Opening a new Resource transfer (`transfer` and `executor:transfer`) by click or
        //    keyboard while a seat question is open.
        let routes: [(&[&str], &str); 2] = [
            (&["terror"], "transfer"),
            (
                &["pass", "event:unshaded", "rally:beneficiary:26july"],
                "executor:transfer",
            ),
        ];
        for (actions, action) in routes {
            for via_key in [false, true] {
                let mut screen = all_human(actions);
                let rev = screen.revision();
                let option = format!("option:{action}");
                let commit = format!("{rev}:{action}");
                screen.click("seat:directorio:hand-over", FIRST);
                assert_eq!(screen.ui().choosing, Some(Directorio));
                if via_key {
                    screen.tab_to(&option);
                    screen.key(KeyCode::Enter);
                    screen.tab_to(&commit);
                    screen.key(KeyCode::Enter);
                } else {
                    screen.click(&option, [1420., 600., 360., 40.]);
                    screen.click(&commit, STRIP);
                }
                assert_eq!(screen.revision(), rev + 1, "{action} via_key={via_key}");
                assert_eq!(screen.ui().choosing, None, "{action} via_key={via_key}");
                assert!(screen.transfer_has_keyboard());
                assert_eq!(
                    screen.marked(),
                    focus_mark::Marked {
                        pressed: Some(focus_mark::Target::Primary),
                        field: false,
                    }
                );
                // Escape cancels selection cleanly (`back`) with no question visible.
                screen.key(KeyCode::Escape);
                assert_eq!(screen.revision(), rev + 2);
                assert_eq!(screen.ui().choosing, None);
                assert!(!screen.transfer_has_keyboard());
            }
        }
    }

    /// #872: asking **Choose its agent** over an authorizing transfer modal (including after
    /// reopening) keeps Tab on the answers, isolates Escape to one action per press, keeps
    /// the requested amount, and preserves #856 double-press protection.
    #[test]
    fn asking_over_a_reopened_transfer_keeps_escape_and_double_press_separate() {
        use Faction::Directorio;
        for via_key in [false, true] {
            let mut screen = all_human(&["terror", "transfer", "ask:3:3", "wait"]);
            let waited_rev = screen.revision();
            screen.click(&format!("{waited_rev}:reopen"), TOP_BAND);
            let rev = screen.revision();
            assert_eq!(screen.ui().transfer.amount(), 3);
            if via_key {
                screen.key(KEYS[Directorio.index()]);
            } else {
                screen.click("seat:directorio:hand-over", FIRST);
            }
            assert_eq!(screen.ui().choosing, Some(Directorio));
            assert!(!screen.transfer_has_keyboard());
            assert_eq!(
                screen.marked(),
                focus_mark::Marked {
                    pressed: Some(focus_mark::Target::Control("seat:directorio:claude".into())),
                    field: false,
                }
            );
            // #856: an immediate second click in the same place starts no client.
            if !via_key {
                screen.click("seat:directorio:claude", FIRST);
                assert_eq!(
                    screen.seats.agents.as_ref().unwrap().client(Directorio),
                    None
                );
                assert_eq!(screen.ui().choosing, Some(Directorio));
                screen.waits();
            }
            // Tab stays on the answers and never reaches modal controls.
            for expected in ["seat:directorio:codex", "seat:directorio:claude"] {
                screen.key(KeyCode::Tab);
                assert_eq!(screen.ui().choice.focus.as_deref(), Some(expected));
                assert_eq!(
                    screen.marked(),
                    focus_mark::Marked {
                        pressed: Some(focus_mark::Target::Control(expected.into())),
                        field: false,
                    }
                );
            }
            // First Escape dismisses only the question; revision and requested amount stay.
            screen.key(KeyCode::Escape);
            assert_eq!(screen.ui().choosing, None);
            assert_eq!(screen.revision(), rev);
            assert!(screen.transfer_has_keyboard());
            assert_eq!(screen.ui().transfer.amount(), 3);
            assert_eq!(
                screen.marked(),
                focus_mark::Marked {
                    pressed: Some(focus_mark::Target::Primary),
                    field: false,
                }
            );
            // Second Escape puts the transfer to Wait.
            screen.key(KeyCode::Escape);
            assert_eq!(screen.revision(), rev + 1);
            assert_eq!(screen.ui().choosing, None);
        }
    }

    /// #872 & `697f7a98`: an agent's Transfer request arriving while keyboard focus is on a
    /// seat question's answer must not steal focus; when focus had already left the answers,
    /// the unfocused question is put away so the modal and seat cards stay in agreement.
    #[test]
    fn an_agents_transfer_request_preserves_answer_focus_and_clears_an_unfocused_question() {
        use Faction::{Directorio, Government};

        // 26July sits as a Codex agent in an open Transfer selection; Government and
        // Directorio remain human.
        let seated_transfer_screen = || {
            let mut evening = Evening::after(Does::Calls, &["terror", "transfer"]);
            evening.press(Press::Launch(PLAYED, Client::Codex));
            evening.news();
            let key = evening.key();
            let (runs, player) = evening.looks(&key);
            (Screen::of(evening), runs, player)
        };

        // 1. Focus on an answer (`claude` or `codex`): agent's `ask:0:3` keeps focus there.
        for tab_to_codex in [false, true] {
            let (mut screen, _runs, player) = seated_transfer_screen();

            screen.key(KEYS[Directorio.index()]);
            let expected_answer = if tab_to_codex {
                screen.key(KeyCode::Tab);
                "seat:directorio:codex"
            } else {
                "seat:directorio:claude"
            };
            assert_eq!(screen.ui().choosing, Some(Directorio));
            assert_eq!(screen.ui().choice.focus.as_deref(), Some(expected_answer));

            let reply = screen.agent_choose(&player, "ask:0:3");
            assert_eq!(reply["status"], "applied", "{reply}");
            let rev = screen.revision();
            assert!(transfer::shown(
                screen.observe().transfer.as_ref(),
                screen.observe().owner,
                screen.ui()
            ));
            assert_eq!(screen.ui().choosing, Some(Directorio));
            assert_eq!(screen.ui().choice.focus.as_deref(), Some(expected_answer));
            assert!(!screen.transfer_has_keyboard());
            assert_eq!(
                screen.marked(),
                focus_mark::Marked {
                    pressed: Some(focus_mark::Target::Control(expected_answer.into())),
                    field: false,
                }
            );

            // First Escape puts away only the question; reading any due edition and pressing
            // Escape a second time waits on the transfer.
            screen.key(KeyCode::Escape);
            assert_eq!(screen.ui().choosing, None);
            assert_eq!(screen.revision(), rev);
            assert!(screen.transfer_has_keyboard());
            assert_eq!(screen.ui().transfer.amount(), 3);
            assert_eq!(
                screen.marked(),
                focus_mark::Marked {
                    pressed: Some(focus_mark::Target::Primary),
                    field: false,
                }
            );
            screen.read_edition();
            screen.key(KeyCode::Escape);
            assert_eq!(screen.revision(), rev + 1);
        }

        // 2. Focus moved off the answers before agent's `ask:0:3`: question is dismissed.
        {
            let (mut screen, _runs, player) = seated_transfer_screen();

            screen.key(KEYS[Directorio.index()]);
            screen.tab_to("seat:syndicate:hand-over");
            assert_eq!(screen.ui().choosing, Some(Directorio));

            let reply = screen.agent_choose(&player, "ask:0:3");
            assert_eq!(reply["status"], "applied", "{reply}");
            let rev = screen.revision();
            assert_eq!(
                screen.ui().choosing,
                None,
                "unfocused question is dismissed when agent request gives modal the keyboard"
            );
            assert!(screen.transfer_has_keyboard());
            assert_eq!(screen.ui().transfer.amount(), 3);
            assert_eq!(
                screen.marked(),
                focus_mark::Marked {
                    pressed: Some(focus_mark::Target::Primary),
                    field: false,
                }
            );
            screen.read_edition();
            screen.key(KeyCode::Escape);
            assert_eq!(screen.revision(), rev + 1);
            assert_eq!(screen.ui().choosing, None);
        }

        // 3. A failed hand-over returns the giver seat to human while a question is open:
        //    answer focus keeps the keyboard; unfocused question is put away.
        for move_focus_off in [false, true] {
            let mut evening = Evening::after(Does::IsNotReady, &["terror", "transfer", "ask:0:3"]);
            let hold = Arc::clone(&evening.clients.held);
            let guard = hold.lock().unwrap();
            evening.frame(vec![Press::Launch(Government, Client::Codex)]);
            let mut screen = Screen::of(evening);
            assert!(!screen.ui().plays(Government));
            screen.key(KEYS[Directorio.index()]);
            if move_focus_off {
                screen.tab_to("seat:syndicate:hand-over");
            }
            drop(guard);
            until(|| screen.seats.agents.as_ref().unwrap().has_news());
            screen.frame();
            assert!(screen.ui().plays(Government));
            if move_focus_off {
                assert_eq!(screen.ui().choosing, None);
                assert!(screen.transfer_has_keyboard());
                assert_eq!(screen.ui().transfer.amount(), 3);
            } else {
                assert_eq!(screen.ui().choosing, Some(Directorio));
                assert!(!screen.transfer_has_keyboard());
                assert_eq!(
                    screen.ui().choice.focus.as_deref(),
                    Some("seat:directorio:claude")
                );
            }
        }
    }

    /// The composer's page covers the cards, and Enter there could publish.
    #[test]
    fn a_key_only_takes_back_while_a_proclamation_is_written() {
        use Faction::{Directorio, Government};
        let mut screen = held(&["terror"], Government);
        let world = screen.app.world_mut();
        world.resource_scope(|world, mut ui: Mut<Interface>| {
            proclamation_composer::open(world.resource::<Play>(), &mut ui);
        });
        screen.key(KEYS[Directorio.index()]);
        assert_eq!(screen.ui().choosing, None);
        screen.key(KEYS[Government.index()]);
        assert!(screen.ui().plays(Government));
    }

    /// The other controls need no wait: the second client after **Hand over**, and F1 to F4,
    /// which take a faction back at any moment.
    #[test]
    fn a_press_on_a_card_holds_up_no_other_control() {
        let mut screen = Screen::of(Evening::begun(Does::Waits));
        screen.click("seat:26july:hand-over", FIRST);
        screen.click("seat:26july:codex", SECOND);
        assert_eq!(screen.client(), Some(Client::Codex));
        screen.key(KEYS[PLAYED.index()]);
        assert!(screen.ui().plays(PLAYED));
        assert_eq!(screen.client(), None);
    }

    /// #856: positions whose decision an agent has, with what the human pinned to read and
    /// the commit that takes the strip's place once they took the faction back.
    const HELD: [(&[&str], Option<&str>, &str); 4] = [
        (&[], Some("option:pass"), "0:pass"),
        (&["terror"], Some("option:transfer"), "1:transfer"),
        (
            &["terror", "kidnap"],
            Some("option:kidnap:roll"),
            "2:kidnap:roll",
        ),
        (
            &["terror", "transfer", "ask:3:1", "authorize:1", "remove"],
            Some("option:done-removal"),
            "5:done-removal",
        ),
    ];

    /// The evening after `actions`, with `faction` handed over to an agent.
    fn held(actions: &[&str], faction: Faction) -> Screen {
        let mut evening = Evening::after(Does::Waits, actions);
        evening.press(Press::Launch(faction, Client::Codex));
        Screen::of(evening)
    }

    /// A double click on the strip's **Take back** commits nothing, though the panel's commit
    /// takes its place, live for what the human pinned.
    #[test]
    fn a_double_click_on_the_strip_commits_nothing() {
        for (actions, pin, commit) in HELD {
            let mut screen = held(actions, PLAYED);
            if let Some(pin) = pin {
                screen.click(pin, [3000., 900., 600., 40.]);
            }
            let before = screen.revision();
            screen.click("seat-strip:take-back", STRIP);
            assert!(screen.ui().plays(PLAYED));
            screen.click(commit, STRIP);
            assert_eq!(screen.revision(), before, "{commit}");
            screen.waits();
            screen.click(commit, STRIP);
            assert_eq!(screen.revision(), before + 1, "{commit}");
        }
    }

    /// Nor does a double Enter. In 26July's positions focus stays on the strip, which is gone,
    /// so there is nothing to press. The last position, a request that Government's agent was
    /// to answer, needs the half second: the transfer modal opens for the human, and Enter
    /// there presses its primary button, wherever focus was.
    #[test]
    fn a_double_enter_on_the_strip_commits_nothing() {
        let asked: &[&str] = &["terror", "transfer", "ask:0:1"];
        let held_by_26july = HELD.map(|(actions, pin, _)| (actions, pin, PLAYED));
        for (actions, pin, faction) in
            held_by_26july
                .into_iter()
                .chain([(asked, None, Faction::Government)])
        {
            let mut screen = held(actions, faction);
            if let Some(pin) = pin {
                screen.focus(pin);
                screen.enter(pin);
            }
            let before = screen.revision();
            screen.focus("seat-strip:take-back");
            screen.enter("seat-strip:take-back");
            assert!(screen.ui().plays(faction));
            screen.key(KeyCode::Enter);
            assert_eq!(screen.revision(), before, "{actions:?}");
        }
    }

    /// #873: a stale **Start fresh** press arriving on the first frame as the one-second hold
    /// expires (before refresh) leaves a healthy or still-starting replacement session, its
    /// launch, notices and the open decision untouched, drops the held button and moves focus
    /// to **Take back**.
    #[test]
    fn a_stale_start_fresh_as_the_hold_expires_leaves_the_session_alone() {
        for via_enter in [false, true] {
            for elapsed_ms in [999_u64, 1_000] {
                let mut evening = Evening::lost();
                evening.activate(PLAYED, "seat:26july:start-fresh", via_enter);
                evening.news();
                let starts_after_first = evening.clients.starts();
                let first_key = evening.key();
                let (_runs, player) = evening.looks(&first_key);
                evening.clear_notice();
                evening.now += Duration::from_millis(992);
                evening.frame(vec![]);
                assert_eq!(
                    evening.card(),
                    (SeatState::Thinking, Some(Recovery::StartFresh))
                );
                // Advance directly without an intervening empty refresh frame.
                evening.now += Duration::from_millis(elapsed_ms - 992);
                evening.reactivate(PLAYED, via_enter);
                assert_eq!(
                    evening.clients.starts(),
                    starts_after_first,
                    "via_enter={via_enter} ms={elapsed_ms}"
                );
                assert_eq!(
                    evening.key(),
                    first_key,
                    "via_enter={via_enter} ms={elapsed_ms}"
                );
                let observed = evening.answered(&json!({"op": "observe", "player": player}));
                assert_eq!(
                    observed["status"], "observed",
                    "via_enter={via_enter} ms={elapsed_ms}: {observed}"
                );
                assert!(
                    evening.ui.notice.text.is_empty(),
                    "via_enter={via_enter} ms={elapsed_ms}: {:?}",
                    evening.ui.notice.text
                );
                assert!(evening.troubles().is_empty());
                assert!(evening.is_undecided());
                let expected_recovery = (elapsed_ms < 1_000).then_some(Recovery::StartFresh);
                assert_eq!(
                    evening.card(),
                    (SeatState::Thinking, expected_recovery),
                    "via_enter={via_enter} ms={elapsed_ms}"
                );
                if via_enter {
                    let expected_focus = if elapsed_ms < 1_000 {
                        Some("seat:26july:start-fresh")
                    } else {
                        Some("seat:26july:take-back")
                    };
                    assert_eq!(
                        evening.focus(),
                        expected_focus,
                        "via_enter={via_enter} ms={elapsed_ms}"
                    );
                }
            }
        }

        // While the replacement is still Starting (has not looked yet), a stale Start fresh
        // at 1,000 ms (click or Enter) must not cancel or replace the in-progress launch.
        for via_enter in [false, true] {
            let mut evening = Evening::lost();
            evening.does(Does::Waits);
            let starts_before = evening.clients.starts();
            evening.activate(PLAYED, "seat:26july:start-fresh", via_enter);
            until(|| evening.clients.starts() == starts_before + 1);
            let first_key = evening.clients.launched();
            evening.clear_notice();
            evening.now += Duration::from_millis(992);
            evening.frame(vec![]);
            assert_eq!(
                evening.card(),
                (SeatState::Starting, Some(Recovery::StartFresh))
            );
            evening.now += Duration::from_millis(8);
            evening.reactivate(PLAYED, via_enter);
            assert_eq!(evening.clients.starts(), starts_before + 1);
            let wanted = evening.answered(&json!({"op": "wanted", "key": first_key}));
            assert_eq!(
                wanted["status"], "wanted",
                "via_enter={via_enter}: {wanted}"
            );
            assert!(evening.ui.notice.text.is_empty());
            assert!(evening.troubles().is_empty());
            assert_eq!(evening.card(), (SeatState::Starting, None));
            if via_enter {
                assert_eq!(evening.focus(), Some("seat:26july:take-back"));
            }
            assert!(evening.is_undecided());
        }

        // Non-deciding faction (Directorio, AtTable) follows the same rule for click and Enter.
        for via_enter in [false, true] {
            let other = Faction::Directorio;
            let mut evening = Evening::begun(Does::Calls);
            evening.press(Press::Launch(other, Client::Codex));
            evening.news();
            let first = evening.key();
            let (runs, _) = evening.looks(&first);
            drop(runs);
            until(|| {
                evening.frame(vec![]);
                evening.card_of(other) == (SeatState::Gone, Some(Recovery::StartFresh))
            });
            evening.activate(other, "seat:directorio:start-fresh", via_enter);
            evening.news();
            let starts_after_first = evening.clients.starts();
            let fresh = evening.key();
            let (_runs, player) = evening.looks(&fresh);
            evening.clear_notice();
            evening.now += Duration::from_millis(992);
            evening.frame(vec![]);
            assert_eq!(
                evening.card_of(other),
                (SeatState::AtTable, Some(Recovery::StartFresh))
            );
            evening.now += Duration::from_millis(8);
            evening.reactivate(other, via_enter);
            assert_eq!(evening.clients.starts(), starts_after_first);
            assert_eq!(evening.key(), fresh);
            let observed = evening.answered(&json!({"op": "observe", "player": player}));
            assert_eq!(observed["status"], "observed", "{observed}");
            assert!(evening.ui.notice.text.is_empty());
            assert!(evening.troubles().is_empty());
            assert_eq!(evening.card_of(other), (SeatState::AtTable, None));
            if via_enter {
                assert_eq!(evening.focus(), Some("seat:directorio:take-back"));
            }
            assert!(evening.is_undecided());
        }
    }

    /// #873: a stale **Wake** press arriving on the first frame as the one-second hold expires
    /// requests no second Wake and never redirects to **Start fresh** or **Take back**, across
    /// `Thinking`, `AtTable`, `Waking` and `Silent` (after a failed wake).
    #[test]
    fn a_stale_wake_as_the_hold_expires_requests_no_wake_and_never_redirects() {
        // 1. Agent answered (Thinking) — click & Enter at 999 ms vs 1,000 ms.
        for via_enter in [false, true] {
            for elapsed_ms in [999_u64, 1_000] {
                let mut evening = Evening::handed_over(Does::Calls);
                let key = evening.key();
                let (_runs, player) = evening.looks(&key);
                evening.pass(60);
                evening.does(Does::Waits);
                evening.activate(PLAYED, "seat:26july:wake", via_enter);
                until(|| evening.clients.wakes() == 1);
                let first_asked = evening.asked(PLAYED);
                evening.answered(&json!({"op": "observe", "player": player}));
                evening.clear_notice();
                evening.now += Duration::from_millis(992);
                evening.frame(vec![]);
                assert_eq!(evening.card(), (SeatState::Thinking, Some(Recovery::Wake)));

                evening.now += Duration::from_millis(elapsed_ms - 992);
                evening.reactivate(PLAYED, via_enter);
                assert_eq!(evening.clients.wakes(), 1);
                assert_eq!(
                    evening.asked(PLAYED),
                    first_asked,
                    "via_enter={via_enter} ms={elapsed_ms}"
                );
                assert_eq!(evening.key(), key);
                assert!(evening.ui.notice.text.is_empty());
                assert!(evening.troubles().is_empty());
                assert!(evening.is_undecided());
                let expected_recovery = (elapsed_ms < 1_000).then_some(Recovery::Wake);
                assert_eq!(evening.card(), (SeatState::Thinking, expected_recovery));
                if via_enter {
                    let expected_focus = if elapsed_ms < 1_000 {
                        Some("seat:26july:wake")
                    } else {
                        Some("seat:26july:take-back")
                    };
                    assert_eq!(evening.focus(), expected_focus);
                }
            }
        }

        // 2. Non-deciding agent answered (AtTable) at 1,000 ms (click and Enter).
        for via_enter in [false, true] {
            let other = Faction::Directorio;
            let mut evening = Evening::begun(Does::Calls);
            evening.press(Press::Launch(other, Client::Codex));
            evening.news();
            let key = evening.key();
            let (_runs, player) = evening.looks(&key);
            evening.pass(60);
            assert_eq!(
                evening.card_of(other),
                (SeatState::Silent { minutes: 1 }, Some(Recovery::Wake))
            );
            evening.does(Does::Waits);
            evening.activate(other, "seat:directorio:wake", via_enter);
            until(|| evening.clients.wakes() == 1);
            let first_asked = evening.asked(other);
            evening.answered(&json!({"op": "observe", "player": player}));
            evening.clear_notice();
            evening.now += Duration::from_millis(992);
            evening.frame(vec![]);
            assert_eq!(
                evening.card_of(other),
                (SeatState::AtTable, Some(Recovery::Wake))
            );
            evening.now += Duration::from_millis(8);
            evening.reactivate(other, via_enter);
            assert_eq!(evening.clients.wakes(), 1);
            assert_eq!(evening.asked(other), first_asked);
            assert!(evening.ui.notice.text.is_empty());
            assert!(evening.troubles().is_empty());
            assert_eq!(evening.card_of(other), (SeatState::AtTable, None));
            if via_enter {
                assert_eq!(evening.focus(), Some("seat:directorio:take-back"));
            }
        }

        // 3. Agent still Waking at 1,000 ms (click and Enter): no spurious notice, no Start
        //    fresh redirect, and focus advances to Start fresh.
        for via_enter in [false, true] {
            let mut evening = Evening::handed_over(Does::Calls);
            let key = evening.key();
            let (_runs, _player) = evening.looks(&key);
            evening.pass(60);
            evening.does(Does::Waits);
            evening.activate(PLAYED, "seat:26july:wake", via_enter);
            until(|| evening.clients.wakes() == 1);
            let first_asked = evening.asked(PLAYED);
            evening.clear_notice();
            evening.now += Duration::from_millis(992);
            evening.frame(vec![]);
            assert_eq!(evening.card(), (SeatState::Waking, Some(Recovery::Wake)));

            evening.now += Duration::from_millis(8);
            evening.reactivate(PLAYED, via_enter);
            assert_eq!(evening.clients.wakes(), 1);
            assert_eq!(evening.key(), key);
            assert_eq!(evening.asked(PLAYED), first_asked);
            assert!(evening.ui.notice.text.is_empty());
            assert_eq!(
                evening.card(),
                (SeatState::Waking, Some(Recovery::StartFresh))
            );
            if via_enter {
                assert_eq!(evening.focus(), Some("seat:26july:start-fresh"));
            }
            assert!(evening.is_undecided());
        }

        // 4. Wake finished Silent (woken == true, trouble posted) at 1,000 ms (click and
        //    Enter): keeps trouble, requests no second Wake, never redirects to Start fresh,
        //    and refreshes card/focus.
        for via_enter in [false, true] {
            let mut evening = Evening::handed_over(Does::Calls);
            let key = evening.key();
            let (_runs, _player) = evening.looks(&key);
            evening.pass(60);
            evening.does(Does::IsSilent);
            evening.activate(PLAYED, "seat:26july:wake", via_enter);
            evening.news();
            assert_eq!(evening.clients.wakes(), 1);
            assert_eq!(evening.troubles(), [SIGNED_OUT]);
            let first_asked = evening.asked(PLAYED);
            evening.clear_notice();
            evening.now += Duration::from_millis(992);
            evening.frame(vec![]);
            assert_eq!(
                evening.card(),
                (SeatState::Silent { minutes: 1 }, Some(Recovery::Wake))
            );

            evening.does(Does::Waits);
            evening.now += Duration::from_millis(8);
            evening.reactivate(PLAYED, via_enter);
            assert_eq!(evening.clients.wakes(), 1);
            assert_eq!(evening.key(), key);
            assert_eq!(evening.asked(PLAYED), first_asked);
            assert_eq!(evening.troubles(), [SIGNED_OUT]);
            assert!(evening.ui.notice.text.is_empty());
            assert_eq!(
                evening.card(),
                (SeatState::Silent { minutes: 1 }, Some(Recovery::StartFresh))
            );
            if via_enter {
                assert_eq!(evening.focus(), Some("seat:26july:start-fresh"));
            }
            assert!(evening.is_undecided());
        }
    }

    /// #873: both click and Enter through the Bevy input handlers (`Screen`) ignore a stale
    /// **Start fresh** or **Wake** on both sides of the one-second mark once the half-second
    /// `SeatPress` guard has elapsed, keep `#856` protection intact, and leave **Take back**
    /// available.
    #[test]
    fn bevy_input_handlers_ignore_a_stale_start_fresh_and_wake_as_the_hold_expires() {
        // 1. Start fresh via Bevy click and Enter at 999 ms and 1,000 ms.
        for via_enter in [false, true] {
            let mut screen = Screen::of(Evening::lost());
            assert_eq!(screen.card(), (SeatState::Gone, Some(Recovery::StartFresh)));
            screen.focus_and_activate("seat:26july:start-fresh", FIRST, via_enter);
            screen.news();
            let starts_after_first = screen.clients.starts();
            let first_key = screen.launch_key();
            let (_runs, player) = screen.looks(&first_key);
            screen.clear_notice();
            screen.advance(Duration::from_millis(992));
            screen.frame();
            assert_eq!(
                screen.card(),
                (SeatState::Thinking, Some(Recovery::StartFresh))
            );
            // Half-second #856 guard has elapsed; only the one-second hold remains.
            screen.waits();
            screen.advance(Duration::from_millis(7));
            screen.activate("seat:26july:start-fresh", FIRST, via_enter);
            assert_eq!(screen.clients.starts(), starts_after_first);
            assert_eq!(screen.launch_key(), first_key);
            assert_eq!(
                screen.card(),
                (SeatState::Thinking, Some(Recovery::StartFresh))
            );

            // Advance directly to 1,000 ms without an empty refresh frame, with #856 elapsed.
            screen.waits();
            screen.advance(Duration::from_millis(1));
            screen.activate("seat:26july:start-fresh", FIRST, via_enter);
            assert_eq!(screen.clients.starts(), starts_after_first);
            assert_eq!(screen.launch_key(), first_key);
            let observed = screen.answered(&json!({"op": "observe", "player": player}));
            assert_eq!(observed["status"], "observed", "{observed}");
            assert!(screen.ui().notice.text.is_empty());
            assert!(screen.ui().troubles.is_empty());
            assert_eq!(screen.revision(), 0);
            assert_eq!(screen.card(), (SeatState::Thinking, None));
            if via_enter {
                assert_eq!(
                    screen.ui().choice.focus.as_deref(),
                    Some("seat:26july:take-back")
                );
            }
            // #856 protects Take back immediately after that press, then works once waits() ends.
            screen.activate("seat:26july:take-back", FIRST, via_enter);
            assert!(!screen.ui().plays(PLAYED));
            screen.waits();
            screen.activate("seat:26july:take-back", FIRST, via_enter);
            assert!(screen.ui().plays(PLAYED));
        }

        // 2. Wake via Bevy click and Enter at 999 ms and 1,000 ms after the agent has answered.
        for via_enter in [false, true] {
            let mut evening = Evening::handed_over(Does::Calls);
            let key = evening.key();
            let (_runs, player) = evening.looks(&key);
            evening.pass(60);
            evening.does(Does::Waits);
            let mut screen = Screen::of(evening);
            assert_eq!(
                screen.card(),
                (SeatState::Silent { minutes: 1 }, Some(Recovery::Wake))
            );
            screen.focus_and_activate("seat:26july:wake", FIRST, via_enter);
            until(|| screen.clients.wakes() == 1);
            screen.answered(&json!({"op": "observe", "player": player}));
            screen.clear_notice();
            screen.advance(Duration::from_millis(992));
            screen.frame();
            assert_eq!(screen.card(), (SeatState::Thinking, Some(Recovery::Wake)));

            // 999 ms with #856 elapsed: still held by the one-second window.
            screen.waits();
            screen.advance(Duration::from_millis(7));
            screen.activate("seat:26july:wake", FIRST, via_enter);
            assert_eq!(screen.clients.wakes(), 1);
            assert_eq!(screen.card(), (SeatState::Thinking, Some(Recovery::Wake)));

            // 1,000 ms directly, with no empty refresh frame and #856 elapsed.
            screen.waits();
            screen.advance(Duration::from_millis(1));
            screen.activate("seat:26july:wake", FIRST, via_enter);
            assert_eq!(screen.clients.wakes(), 1);
            assert_eq!(screen.launch_key(), key);
            assert!(screen.ui().notice.text.is_empty());
            assert!(screen.ui().troubles.is_empty());
            assert_eq!(screen.card(), (SeatState::Thinking, None));
            if via_enter {
                assert_eq!(
                    screen.ui().choice.focus.as_deref(),
                    Some("seat:26july:take-back")
                );
            }
            // F2 still takes back immediately regardless of the half-second guard.
            screen.key(KEYS[PLAYED.index()]);
            assert!(screen.ui().plays(PLAYED));
        }
    }

    /// #873: legitimate retries at the one-second mark (Wake after `Became::AtWork`, Start
    /// fresh after `Became::Failed`, and an offered Start fresh after Wake) keep working,
    /// while a stale recovery press once the match has ended does nothing.
    #[test]
    fn legitimate_retries_work_at_one_second_while_an_ended_match_honors_none() {
        // 1. Busy agent (Became::AtWork): Wake is held at 999 ms and retries cleanly at 1,000 ms.
        {
            let mut evening = Evening::handed_over(Does::Calls);
            let key = evening.key();
            let (_runs, _player) = evening.looks(&key);
            evening.pass(60);
            evening.does(Does::IsAtWork);
            evening.click();
            evening.news();
            assert_eq!(evening.clients.wakes(), 1);
            assert_eq!(evening.troubles(), [SIGNED_OUT]);

            evening.now += Duration::from_millis(999);
            evening.click();
            assert_eq!(evening.clients.wakes(), 1);
            assert_eq!(evening.troubles(), [SIGNED_OUT]);

            evening.does(Does::Waits);
            evening.now += Duration::from_millis(1);
            evening.click();
            until(|| evening.clients.wakes() == 2);
            assert!(evening.troubles().is_empty());
            assert_eq!(evening.card(), (SeatState::Waking, Some(Recovery::Wake)));
        }

        // 2. Refused Start fresh (Became::Failed -> Gone): held at 999 ms, retries at 1,000 ms
        //    with the same client and preserves the open decision.
        {
            let mut evening = Evening::lost();
            evening.does(Does::IsNotReady);
            evening.click();
            evening.news();
            let starts_after_first = evening.clients.starts();
            let failed_key = evening.key();
            assert_eq!(
                evening.card(),
                (SeatState::Gone, Some(Recovery::StartFresh))
            );
            assert_eq!(evening.troubles(), [SIGNED_OUT]);

            evening.now += Duration::from_millis(999);
            evening.click();
            assert_eq!(evening.clients.starts(), starts_after_first);
            assert_eq!(evening.key(), failed_key);

            evening.does(Does::Calls);
            evening.now += Duration::from_millis(1);
            evening.click();
            evening.news();
            assert_eq!(evening.clients.starts(), starts_after_first + 1);
            let fresh_key = evening.key();
            assert_ne!(fresh_key, failed_key);
            assert_eq!(evening.client(PLAYED), Some(Client::Codex));
            assert!(evening.troubles().is_empty());
            let _kept = evening.looks(&fresh_key);
            assert!(evening.is_undecided());
        }

        // 3. Offered Start fresh after Wake replaces the stalled session with the same client
        //    and preserves the decision.
        {
            let mut evening = Evening::handed_over(Does::Calls);
            let first_key = evening.key();
            let (_runs, old_player) = evening.looks(&first_key);
            evening.pass(60);
            evening.does(Does::Waits);
            evening.click();
            until(|| evening.clients.wakes() == 1);
            evening.pass(1);
            assert_eq!(
                evening.card(),
                (SeatState::Waking, Some(Recovery::StartFresh))
            );
            evening.does(Does::Calls);
            evening.click();
            evening.news();
            let fresh_key = evening.key();
            assert_ne!(fresh_key, first_key);
            assert_eq!(evening.client(PLAYED), Some(Client::Codex));
            let old = evening.answered(&json!({"op": "observe", "player": old_player}));
            assert_eq!(old["status"], "closed", "{old}");
            let _kept = evening.looks(&fresh_key);
            assert!(evening.is_undecided());
        }

        // 4. Stale Wake or Start fresh once the match has ended (!Stands::goes_on) does nothing,
        //    even if the previous frame still showed that recovery.
        for start_fresh in [false, true] {
            let mut evening = if start_fresh {
                Evening::lost()
            } else {
                let mut e = Evening::handed_over(Does::Calls);
                let key = e.key();
                let (_runs, _player) = e.looks(&key);
                e.pass(60);
                e
            };
            let before_key = evening.key();
            let before_starts = evening.clients.starts();
            let before_wakes = evening.clients.wakes();
            assert_eq!(
                evening.card().1,
                Some(if start_fresh {
                    Recovery::StartFresh
                } else {
                    Recovery::Wake
                })
            );
            // End the match on the session without refreshing ui.recoveries first.
            evening.load_final_cards();
            evening.end_match_without_refresh();
            evening.clear_notice();

            // Stale button press arrives before refresh.
            evening.click();
            assert_eq!(evening.key(), before_key);
            assert_eq!(evening.clients.starts(), before_starts);
            assert_eq!(evening.clients.wakes(), before_wakes);
            assert!(evening.ui.notice.text.is_empty());
            assert_eq!(evening.card().1, None);
        }
    }

    /// #883: when a superseded `Wake` posts its discarded mailbox entry before the
    /// replacement `StartFresh` thread writes its launch key, `Evening::news` must not wake
    /// on the stale entry; it waits for the live `StartFresh` completion.
    #[test]
    fn superseded_wake_news_does_not_satisfy_live_start_fresh_wait() {
        let mut evening = Evening::handed_over(Does::Calls);
        let first_key = evening.key();
        let (_runs, old_player) = evening.looks(&first_key);
        evening.pass(60);
        evening.does(Does::Waits);
        let before_posted = evening.posted();
        evening.click();
        until(|| evening.clients.wakes() == 1);
        evening.pass(1);
        assert_eq!(
            evening.card(),
            (SeatState::Waking, Some(Recovery::StartFresh))
        );

        let hold_start = Arc::clone(&evening.clients.hold_start);
        hold_start.store(true, Ordering::SeqCst);
        evening.does(Does::Calls);
        evening.click();
        // Force the superseded Wake to post its `given_up` mailbox entry while `StartFresh`
        // is still blocked before updating `StandIn::key`.
        until(|| evening.posted() > before_posted);
        let agents = evening.seats.agents.as_ref().unwrap();
        assert!(agents.has_news());
        assert!(!agents.has_live_news());
        assert_eq!(evening.key(), first_key);

        std::thread::scope(|scope| {
            // Keep `StartFresh` paused briefly while `evening.news()` runs so a wait on raw
            // `has_news()` would return early with `first_key`; the live-news wait does not
            // depend on this delay.
            scope.spawn(move || {
                std::thread::sleep(Duration::from_millis(40));
                hold_start.store(false, Ordering::SeqCst);
            });
            evening.news();
        });

        let fresh_key = evening.key();
        assert_ne!(fresh_key, first_key);
        assert_eq!(evening.client(PLAYED), Some(Client::Codex));
        let old = evening.answered(&json!({"op": "observe", "player": old_player}));
        assert_eq!(old["status"], "closed", "{old}");
        let _kept = evening.looks(&fresh_key);
        assert!(evening.is_undecided());
    }

    /// #801 (AC 6): On the live table (`Screen`), the human can split and transfer Cash via the
    /// panel's Cash icons while an agent decides (rejecting the agent's stale submission without
    /// effect), and an agent can transfer Cash while the human decides (keeping the human's turn,
    /// updating the panel, and emitting no spurious edition).
    #[test]
    fn human_and_agent_transfer_partial_cash_during_each_others_turns() {
        use Faction::{Directorio, Government, Syndicate};
        let mut start = crate::Start {
            current_card: 7,
            draw_deck: vec![45],
            eligible: [false, false, false, true],
            resources: [20; 4],
            ..crate::Start::standard(1)
        };
        let havana = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
        havana.cash.push(crate::CashHolder {
            faction: Government,
            kind: crate::Kind::Police,
            state: crate::State::Ordinary,
            cash: 2,
        });
        let dir = tempfile::tempdir().unwrap();
        let (seats, clients) = seats_with(dir.path(), Does::Calls);
        let mut play = test_play(dir.path().join("unused.json"));
        let save = dir.path().join("partial-cash.json");
        play.options.save = save.clone();
        let mut session = Session::create_from(&save, start).unwrap();
        for action in ["syndicate:construct", "construct:havana:place"] {
            let seen = session.observe();
            session
                .submit(
                    seen.owner,
                    seen.revision,
                    &format!("{}:{action}", seen.revision),
                )
                .unwrap();
        }
        play.session = Some(session);
        let mut screen = Screen::of(Evening {
            seats,
            clients,
            play,
            ui: Interface::default(),
            now: Instant::now(),
            posted: Arc::default(),
            _dir: dir,
        });

        // 1. Hand Syndicate (deciding) to Codex; human Government clicks Cash 2 to send 1 of 2
        // Cash to Directorio during agent Syndicate's turn.
        screen.click("seat:syndicate:hand-over", FIRST);
        screen.waits();
        screen.click("seat:syndicate:codex", FIRST);
        screen.news();
        let syn_key = screen.launch_key();
        let (_syn_runs, syn_player) = screen.looks(&syn_key);
        let stale_rev = screen.revision();

        let holder = "cash-transfer:havana:government:police:1";
        let split = format!("{holder}:to:directorio:underground:amount:1");
        let panel = [1400., 600., 40., 40.];
        screen.click(&format!("option:{holder}-cash:2"), panel);
        assert_eq!(screen.ui().choice.cash_send.get(holder), Some(&1));
        screen.click(&format!("option:{split}"), panel);
        assert_eq!(screen.ui().choice.pinned.as_deref(), Some(split.as_str()));
        screen.click(&format!("{stale_rev}:{split}"), panel);
        assert_eq!(screen.revision(), stale_rev + 1);
        assert_eq!(screen.observe().owner, Syndicate);

        // Agent Syndicate's stale Finish at the earlier revision is refused without effect.
        let before_stale = screen.observe();
        let refused = screen.answered(&json!({
            "op": "choose",
            "player": syn_player,
            "revision": stale_rev,
            "id": format!("{stale_rev}:end-construct"),
        }));
        assert_eq!(refused["status"], "refused", "{refused}");
        assert_eq!(screen.observe(), before_stale);

        // 2. Take Syndicate back (human decides) and hand Government to Codex: agent Government
        // transfers its remaining 1 Cash to Troops while human Syndicate decides.
        screen.waits();
        screen.click("seat:syndicate:take-back", FIRST);
        screen.waits();
        screen.click("seat:government:hand-over", FIRST);
        screen.waits();
        screen.click("seat:government:codex", FIRST);
        screen.news();
        let gov_key = screen.launch_key();
        let (_gov_runs, gov_player) = screen.looks(&gov_key);
        let rev_before_agent = screen.revision();
        let move_gov = format!("{rev_before_agent}:{holder}:to:government:troops");
        let ok = screen.answered(&json!({
            "op": "choose",
            "player": gov_player,
            "revision": rev_before_agent,
            "id": move_gov,
        }));
        assert_eq!(ok["status"], "applied", "{ok}");
        assert_eq!(screen.observe().owner, Syndicate);
        assert!(
            !screen.ui().editions.due(),
            "an agent's Cash transfer during a human's turn opens no Edition"
        );
        // Agent Government's stale repeat is refused without effect.
        let after_agent = screen.observe();
        let stale_gov = screen.answered(&json!({
            "op": "choose",
            "player": gov_player,
            "revision": rev_before_agent,
            "id": format!("{rev_before_agent}:{holder}:to:directorio:underground"),
        }));
        assert_eq!(stale_gov["status"], "refused", "{stale_gov}");
        assert_eq!(screen.observe(), after_agent);
        assert_eq!(
            after_agent
                .spaces
                .iter()
                .find(|s| s.id == "havana")
                .unwrap()
                .cash
                .iter()
                .map(|c| (c.faction, c.kind, c.cash))
                .collect::<Vec<_>>(),
            [
                (Directorio, crate::Kind::Guerrilla, 1),
                (Government, crate::Kind::Troops, 1),
            ]
        );
    }
}
