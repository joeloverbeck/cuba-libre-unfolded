//! Faction seats (#203, foundation 5): what an external agent session may do and see at
//! a running match, with no window. The session of an agent that the table started sits as
//! the one faction it was started for, waits until that faction has a decision, observes
//! its view, makes a choice at the revision it saw, and leaves. The table hosts the socket
//! and drives the [`Host`] once per frame (`tabletop::faction_seats`).
//!
//! Who holds each seat, the held choices and the waits are `unfolded_agent_players::seats`,
//! which no game owns. What follows here is Cuba Libre's: who decides, what a faction may
//! know ([`View`]), what it is told as it first looks ([`Brief`]), the requests and the
//! answers' words.
//!
//! **Who decides** is asked of the rules authority for each choice, never for the position
//! as a whole: while a giver decides a Transfer request, or an owner of Cash a Cash
//! request, the withdrawal stays the asker's own (#757, #808). A session's event is that
//! its faction is the deciding one and has a choice this build plays. A faction that only
//! owns a withdrawal sees it in its view and is not woken for it, nor is a giver whose
//! session answered Wait, until a new decision comes. Turning the card is the human's and
//! is no agent's choice.
//!
//! A choice goes through [`Game::submit`] with the faction, the revision and the choice's
//! id, by way of the table's own commit, which saves it before it is shown. It is applied
//! at once when the table is settled, and held otherwise. Who plays which faction is
//! runtime state, in no save.
//!
//! **The one way to a seat.** The human hands a faction over by having the table start an
//! agent for it (`agent_clients`), which [launches](Host::launch) it here. Only the session
//! that has the launch's key sits there, and only while its client's program keeps a request
//! of its own open. Answering that request, or the table's end, closes the client.
//!
//! **Recovery** (unfolded-tabletop#306). A launched session that stops, or whose client ends,
//! leaves its faction handed over and its decision open. [`Host::start_fresh`] puts another
//! launch in its place: the old key, session, held choice and client count for nothing from
//! then on, whatever still comes of them.

mod brief;
mod view;

pub use brief::{Brief, Pieces};
pub use view::{Stands, View};

use crate::{Choice, Faction, Game, Observation, Transfer, reports::Report, save::Proclamation};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{cell::LazyCell, collections::BTreeMap, sync::Arc, time::Instant};
use unfolded_agent_players::seats::{
    self, Accepted, AfterSubmit, Ended, Event, Heard, Holder, Joining, Outcome, Pending, Refusal,
    Released, Seats, Submitted, Then, Told, Waiting,
};

/// Who plays a faction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Player {
    /// The human at the table.
    Human,
    /// Handed over, and no session of its agent's sits there. It waits and never acts.
    Nobody,
    /// An agent session.
    Agent,
}

/// What the table shows of one faction's seat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "state")]
pub enum SeatState {
    #[default]
    Human,
    /// The table starts its agent, whose session has not sat down yet.
    Starting,
    /// The client of the table's agent has ended, or its session has, and its faction is
    /// still handed over.
    Gone,
    /// Its session holds it, and nothing is asked of it. It waits, was heard from in the last
    /// minute, or the match can go no further.
    AtTable,
    /// Its session's decision is open.
    Thinking,
    /// Its session was not heard from for this long, and does not wait, while the match goes
    /// on. The window also says this of a client that runs and whose session never looked.
    Silent { minutes: u64 },
    /// The table is having its silent agent go on, and has not heard from it since. The
    /// window says this (`tabletop::faction_seats`), and the [`Host`] never does.
    Waking,
    /// It is the deciding faction, and this build plays none of its options.
    BuildEnds,
}

/// The table a session plays at, as the host reaches it.
pub trait Table {
    fn game(&self) -> &Game;
    /// The current position, shared by tables that already observed it for play.
    fn observation(&self) -> Arc<Observation> {
        Arc::new(self.game().observe())
    }
    /// A report of each action of the match so far, whole, in order.
    fn reports(&self) -> Vec<Report>;
    /// Each public proclamation, whole, in publication order.
    fn proclamations(&self) -> &[Proclamation];
    /// Whether a choice applied now would be seen: nothing is in motion and nothing of
    /// the human's is open.
    fn settled(&self) -> bool;
    /// Submit `choice` as `faction` through the one checked submission, saved before it
    /// is shown. An error leaves the position and the save as they were.
    fn commit(&mut self, faction: Faction, revision: u64, choice: &str) -> Result<(), String>;
    /// Publish public text as the faction the host authenticated.
    fn publish(
        &mut self,
        faction: Faction,
        revision: u64,
        card: u8,
        text: &str,
    ) -> Result<(), String>;
}

/// An answer to a request, for the connection that sent it.
pub type Answer<R> = (R, Value);

/// A choice a session made, with its label then, to name it once the match moved on.
#[derive(Clone, Debug)]
struct Chosen {
    id: String,
    label: String,
}

/// How a submission stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Standing {
    Applied,
    Held,
    Released,
}

impl Standing {
    fn word(self) -> &'static str {
        match self {
            Self::Applied => "applied",
            Self::Held => "held",
            Self::Released => "released",
        }
    }
}

/// What the host keeps of a session beside its seat.
struct Session {
    id: String,
    /// The revision its own Wait on a Transfer request made, while nothing else has
    /// happened: its faction still decides, and it has no new decision.
    set_aside: Option<u64>,
    /// Whether it was told its seat brief, which comes with its first view and with each one
    /// that it asks for. Its tool server takes the seat, and its model reads nothing of that.
    briefed: bool,
}

/// A faction whose agent the table starts itself.
struct Launched<R> {
    /// What lets the session of this launch sit, and no other.
    key: String,
    program: Program<R>,
    /// Whether its session ever sat.
    sat: bool,
}

/// The program that runs one launch's client in its window.
enum Program<R> {
    /// It has not come to the table yet.
    Awaited,
    /// Its client runs, or is about to, while it keeps this request open.
    Open(R),
    Ended,
}

impl<R> Program<R> {
    fn open(&self) -> Option<&R> {
        match self {
            Self::Open(request) => Some(request),
            _ => None,
        }
    }
    fn into_open(self) -> Option<R> {
        match self {
            Self::Open(request) => Some(request),
            _ => None,
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    /// The client of the launch with this key runs for as long as this stays unanswered.
    Runs {
        key: String,
    },
    /// Whether the launch with this key still wants its client, which its program asks
    /// before it runs it. A request that is held open says nothing of a table that is slow.
    Wanted {
        key: String,
    },
    /// The session of the launch with this key takes its seat.
    Sit {
        key: String,
    },
    Wait {
        player: String,
    },
    Observe {
        player: String,
    },
    Publish {
        player: String,
        revision: u64,
        card: u8,
        text: String,
    },
    Choose {
        player: String,
        revision: u64,
        id: String,
        /// Then wait, on the same answer, for what needs the session next.
        #[serde(default)]
        wait: bool,
    },
    Leave {
        player: String,
    },
}

/// The faction seats of one table, the sessions that hold them and their requests in
/// progress. `R` is how the transport answers a request.
pub struct Host<R> {
    seats: Seats<Faction, Chosen, R, (Chosen, Standing)>,
    sessions: Vec<Session>,
    launched: BTreeMap<usize, Launched<R>>,
    /// The waits of sessions that the table ended. An answer would cost each
    /// another turn of its model's, so they stay open until the client is closed.
    let_go: Vec<R>,
    hung_up: fn(&R) -> bool,
}

impl<R> Default for Host<R> {
    fn default() -> Self {
        Self::with_hung_up(|_| false)
    }
}

/// The rules and the table, as a submission reaches them.
struct Rules<'a, T> {
    table: &'a mut T,
    /// The revision that answering Wait made, for the faction that did.
    set_aside: Option<(Faction, u64)>,
}

impl<T: Table> seats::Game for Rules<'_, T> {
    type Seat = Faction;
    type Choice = Chosen;

    fn revision(&self) -> u64 {
        self.table.game().revision
    }

    fn settled(&self) -> bool {
        self.table.settled()
    }

    fn check(&self, seat: &Faction, choice: &Chosen) -> Result<(), String> {
        let game = self.table.game();
        if game
            .choices()
            .iter()
            .any(|offered| offered.id == choice.id && offered.turns_the_card())
        {
            return Err("The human turns the card; it is no agent's choice.".into());
        }
        // The same submission, on a copy that goes nowhere.
        game.clone()
            .submit(*seat, game.revision, &choice.id)
            .map(drop)
    }

    fn commit(&mut self, seat: &Faction, choice: &Chosen) -> Result<(), String> {
        let revision = self.revision();
        self.table.commit(*seat, revision, &choice.id)?;
        let game = self.table.game();
        if waited_on(game) == Some(*seat) {
            self.set_aside = Some((*seat, game.revision));
        }
        Ok(())
    }
}

/// The giver that set a pending Transfer request aside, if one did.
fn waited_on(game: &Game) -> Option<Faction> {
    match &game.transfer {
        Some(Transfer::Authorizing {
            giver,
            waited: true,
            ..
        }) => Some(*giver),
        _ => None,
    }
}

/// What the host needs to show the seats and wake a waiting faction. An open
/// decision can include choices owned by a faction other than its decider.
#[derive(Clone, Copy)]
pub struct Turn {
    revision: u64,
    owner: Faction,
    pub(crate) stands: Stands,
    decides: Option<Faction>,
}

impl Turn {
    pub(crate) fn observed(seen: &Observation) -> Self {
        Self::new(seen.revision, seen.owner, &seen.choices, seen.ended)
    }

    fn new(revision: u64, owner: Faction, choices: &[Choice], ended: bool) -> Self {
        let decides = choices
            .iter()
            .any(|choice| choice.owner == owner && choice.supported && !choice.turns_the_card())
            .then_some(owner);
        Self {
            revision,
            owner,
            stands: Stands::among(choices, ended),
            decides,
        }
    }
}

impl From<&Game> for Turn {
    fn from(game: &Game) -> Self {
        Self::new(game.revision, game.owner(), &game.choices(), game.ended())
    }
}

impl<R> Host<R> {
    pub fn new() -> Self {
        Self::default()
    }

    /// A host whose [`receive`](Self::receive) polls check `hung_up` before telling any wait.
    pub fn with_hung_up(hung_up: fn(&R) -> bool) -> Self {
        Self {
            seats: Seats::with_following(Faction::ALL),
            sessions: Vec::new(),
            launched: BTreeMap::new(),
            let_go: Vec::new(),
            hung_up,
        }
    }

    pub fn player(&self, faction: Faction) -> Player {
        match self.seats.holder(&faction) {
            Holder::Human => Player::Human,
            Holder::Unclaimed => Player::Nobody,
            Holder::Session(_) => Player::Agent,
        }
    }

    pub fn players(&self) -> [Player; 4] {
        Faction::ALL.map(|faction| self.player(faction))
    }

    /// Hand `faction` over to an agent that the table starts itself: to the one session that
    /// has `key`, a secret of this launch. A faction that is not the human's stays as it is.
    pub fn launch(&mut self, faction: Faction, key: &str) {
        if self.player(faction) == Player::Human {
            self.seats.hand_over(&faction);
            let launched = Launched {
                key: key.to_owned(),
                program: Program::Awaited,
                sat: false,
            };
            self.launched.insert(faction.index(), launched);
        }
    }

    /// Whether the client of `faction`'s launch runs, or is about to.
    pub fn client_runs(&self, faction: Faction) -> bool {
        let launched = self.launched.get(&faction.index());
        launched.is_some_and(|it| it.program.open().is_some())
    }

    /// Have the launch with `key` take the place of `faction`'s launch before it, whose
    /// session ends as [`take_back`](Self::take_back) says. The faction is the human's at no
    /// moment, and its decision stays open for the session of the new launch. Nothing changes
    /// where the human plays.
    #[must_use = "The answers to the ended session's held requests"]
    pub fn start_fresh(&mut self, faction: Faction, key: &str) -> Vec<Answer<R>> {
        if self.player(faction) == Player::Human {
            return Vec::new();
        }
        let now = format!("Another session plays {} now", faction.name());
        let answers = self.end_session(faction, &now);
        self.launch(faction, key);
        answers
    }

    /// The client of `faction`'s launch is of no use: it is closed, or does not start any
    /// more, and the faction stays handed over with its decision open.
    #[must_use = "The answers to the ended session's held requests"]
    pub fn dismiss(&mut self, faction: Faction) -> Vec<Answer<R>> {
        let Some(launched) = self.launched.get_mut(&faction.index()) else {
            return Vec::new();
        };
        let open = std::mem::replace(&mut launched.program, Program::Ended).into_open();
        let left = self.leave_seat(faction);
        self.let_go.extend(left.into_iter().map(|(reply, _)| reply));
        open.map(|request| (request, closed(UNWANTED)))
            .into_iter()
            .collect()
    }

    /// The human plays `faction` again. The session that held it ends: its client is closed,
    /// each later request by its identity is answered that it ended, and a choice of its that
    /// was held is not applied. A wait of its stays unanswered, since an answer would cost a
    /// turn of its model's.
    #[must_use = "The answers to the ended session's held requests"]
    pub fn take_back(&mut self, faction: Faction) -> Vec<Answer<R>> {
        let now = format!("The human plays {} now", faction.name());
        self.end_session(faction, &now)
    }

    /// End `faction`'s session, and its launch, because of what is so `now`. The faction is
    /// the human's.
    fn end_session(&mut self, faction: Faction, now: &str) -> Vec<Answer<R>> {
        let held = match self.seats.holder(&faction) {
            Holder::Session(id) => self
                .seats
                .held(&id)
                .map(|(_, choice)| format!(" Your held choice, {}, was not applied.", choice.label))
                .unwrap_or_default(),
            _ => String::new(),
        };
        let reason = format!("{now}, so your session ended: stop.{held}");
        let ended = self.seats.take_back(&faction, &reason);
        let mut answers = self.ended(ended, &reason);
        if let Some(launched) = self.launched.remove(&faction.index()) {
            self.let_go
                .extend(answers.drain(..).map(|(reply, _)| reply));
            let open = launched.program.into_open();
            answers.extend(open.map(|request| (request, closed(&reason))));
        }
        answers
    }

    /// End every session, for `reason`: the table closes.
    #[must_use = "The answers to the ended sessions' held requests"]
    pub fn close(&mut self, reason: &str) -> Vec<Answer<R>> {
        let clients = std::mem::take(&mut self.launched);
        let clients = clients
            .into_values()
            .filter_map(|it| it.program.into_open());
        let let_go = std::mem::take(&mut self.let_go);
        let mut answers: Vec<_> = clients
            .chain(let_go)
            .map(|reply| (reply, closed(reason)))
            .collect();
        let ended = self.seats.close(reason);
        answers.extend(self.ended(ended, reason));
        answers
    }

    fn ended(
        &mut self,
        ended: impl IntoIterator<Item = Ended<Chosen, R>>,
        reason: &str,
    ) -> Vec<Answer<R>> {
        let mut answers = Vec::new();
        for ended in ended {
            self.sessions.retain(|known| known.id != ended.identity);
            answers.extend(ended.wait.map(|reply| (reply, closed(reason))));
        }
        answers
    }

    /// What the table shows of `faction`'s seat.
    pub fn state(&self, faction: Faction, turn: impl Into<Turn>, now: Instant) -> SeatState {
        let holder = self.seats.holder(&faction);
        if matches!(holder, Holder::Human) {
            return SeatState::Human;
        }
        let turn = turn.into();
        if turn.owner == faction && turn.stands == Stands::BuildEnds {
            return SeatState::BuildEnds;
        }
        if matches!(holder, Holder::Unclaimed) {
            return match self.launched.get(&faction.index()) {
                Some(it) if !it.sat && !matches!(it.program, Program::Ended) => SeatState::Starting,
                _ => SeatState::Gone,
            };
        }
        let decides = turn.decides == Some(faction);
        // A session waits for as long as something can still come.
        if !decides && !turn.stands.goes_on() {
            return SeatState::AtTable;
        }
        let silence = self
            .seats
            .silence(&faction, self.decision(faction, turn), now)
            .unwrap_or_default();
        match silence.as_secs() / 60 {
            0 if decides => SeatState::Thinking,
            0 => SeatState::AtTable,
            minutes => SeatState::Silent { minutes },
        }
    }

    /// Whether `faction`'s session has a choice that waits for the table to settle.
    pub fn holds_choice(&self, faction: Faction) -> bool {
        matches!(self.seats.holder(&faction), Holder::Session(id) if self.seats.held(&id).is_some())
    }

    /// Whether `faction`'s session waits.
    pub fn waits(&self, faction: Faction) -> bool {
        matches!(self.seats.holder(&faction), Holder::Session(id) if self.seats.waits(&id))
    }

    /// Whether [`poll`](Self::poll) would do anything now at a table that is `settled` or
    /// not, including ending a held wait whose client has died.
    pub fn due(
        &self,
        turn: impl Into<Turn>,
        settled: bool,
        hung_up: impl Fn(&R) -> bool,
        now: Instant,
    ) -> bool {
        let open = self.launched.values().filter_map(|it| it.program.open());
        if open.chain(&self.let_go).any(&hung_up) {
            return true;
        }
        let turn = turn.into();
        self.seats.due(
            turn.revision,
            settled,
            hung_up,
            |id, &faction| {
                decision_for(&self.sessions, Some(id), faction, turn)
                    .map(Event::<std::convert::Infallible>::Decision)
            },
            now,
        )
    }

    /// Answer one request line now, or hold it: the answers to held ones come from here
    /// and from [`poll`](Self::poll).
    pub fn receive(
        &mut self,
        line: &str,
        reply: R,
        table: &mut impl Table,
        now: Instant,
    ) -> Vec<Answer<R>> {
        let request = match serde_json::from_str::<Request>(line) {
            Ok(request) => request,
            Err(error) => {
                let player = serde_json::from_str::<Value>(line)
                    .ok()
                    .and_then(|value| value["player"].as_str().map(str::to_owned));
                let reason = format!(
                    "Not a request ({error}). A session may sit, wait, observe, publish, choose or leave."
                );
                let answer = if let Some(id) = player.as_deref()
                    && let Heard::Seated(&faction) = self.seats.hear(id, now)
                {
                    self.answer(id, faction, "refused", Some(reason), table)
                } else {
                    refused(reason)
                };
                return vec![(reply, answer)];
            }
        };
        let id = match &request {
            Request::Runs { key } => return self.runs(key, reply),
            Request::Wanted { key } => return vec![(reply, self.wanted(key))],
            Request::Sit { key } => return self.sit(key, reply, now),
            Request::Wait { player }
            | Request::Observe { player }
            | Request::Publish { player, .. }
            | Request::Choose { player, .. }
            | Request::Leave { player } => player.clone(),
        };
        let faction = match self.seats.hear(&id, now) {
            Heard::Seated(&faction) => faction,
            Heard::Ended(reason) => return vec![(reply, closed(reason))],
            Heard::Unknown => {
                return vec![(
                    reply,
                    refused(format!(
                        "No session {id} holds a seat at this table. An identity ends with its session."
                    )),
                )];
            }
        };
        match request {
            Request::Runs { .. } | Request::Wanted { .. } | Request::Sit { .. } => {
                unreachable!("Answered above")
            }
            Request::Observe { .. } => {
                vec![(reply, self.answer(&id, faction, "observed", None, table))]
            }
            Request::Publish {
                revision,
                card,
                text,
                ..
            } => {
                let (status, error) = match table.publish(faction, revision, card, &text) {
                    Ok(()) => ("published", None),
                    Err(error) => ("refused", Some(error)),
                };
                vec![(reply, self.answer(&id, faction, status, error, table))]
            }
            Request::Leave { .. } => {
                let left = self.seats.leave(&id);
                let mut answers = self.ended(left, "You left the table.");
                answers.push((
                    reply,
                    json!({"ok": true, "mode": MODE, "status": "left", "player": id}),
                ));
                answers
            }
            Request::Wait { .. } => {
                self.settle(table);
                let pending = self.pending(faction, Turn::observed(&table.observation()));
                match self.seats.wait(&id, reply, None, pending, now) {
                    Waiting::Refused(reply) => {
                        let reason =
                            "You were told of this decision, and it waits for you: choose.";
                        vec![(
                            reply,
                            self.answer(&id, faction, "refused", Some(reason.into()), table),
                        )]
                    }
                    Waiting::Held { replaced } => {
                        let mut answers: Vec<_> = replaced
                            .map(|older| (older, replaced_by(&id)))
                            .into_iter()
                            .collect();
                        answers.extend(self.poll(table, self.hung_up, now));
                        answers
                    }
                }
            }
            Request::Choose {
                revision,
                id: choice,
                wait,
                ..
            } => {
                let submitted = self.choose(&id, revision, &choice, table);
                let then = if wait { Then::Wait(None) } else { Then::Answer };
                self.submitted((&id, reply), faction, submitted, then, table, now)
            }
        }
    }

    /// Apply or release the choices whose moment has come, end any held wait whose client
    /// has died, and then answer every remaining wait that has something to be told.
    pub fn poll(
        &mut self,
        table: &mut impl Table,
        hung_up: impl Fn(&R) -> bool,
        now: Instant,
    ) -> Vec<Answer<R>> {
        self.let_go.retain(|reply| !hung_up(reply));
        self.release_ended(&hung_up);
        self.settle(table);
        // A poll with no waiting session needs no observation. A waiting session
        // and its answer see the same position, after settling any held choices.
        let seen = LazyCell::new(|| table.observation());
        let turn = LazyCell::new(|| Turn::observed(&seen));
        let frame = self.seats.frame(
            hung_up,
            |id, &faction| {
                decision_for(&self.sessions, Some(id), faction, *turn)
                    .map(Event::<std::convert::Infallible>::Decision)
            },
            now,
        );
        let mut answers = Vec::new();
        for woken in frame.answers {
            let (status, reason) = match woken.told {
                Told::Decision { .. } => ("decision", None),
                Told::Released { released, .. } => ("released", Some(unapplied(&released))),
                Told::Elapsed => unreachable!("No wait has a period"),
                Told::News(nothing) => match nothing {},
            };
            let mut answer = self.view_answer(&woken.identity, woken.seat, status, &seen, table);
            if let Some(reason) = reason {
                answer["reason"] = json!(reason);
            }
            said_of(&mut answer, woken.following);
            answers.push((woken.reply, answer));
        }
        answers
    }

    /// Keep the request of a launched client's program for as long as the client may run, or
    /// answer it, which closes the client.
    fn runs(&mut self, key: &str, reply: R) -> Vec<Answer<R>> {
        match self.launched.values_mut().find(|it| it.key == key) {
            Some(launched) if matches!(launched.program, Program::Awaited) => {
                launched.program = Program::Open(reply);
                Vec::new()
            }
            _ => vec![(reply, closed(UNWANTED))],
        }
    }

    /// Its `runs` may still be on its way: the two come over connections of their own.
    fn wanted(&self, key: &str) -> Value {
        let mut launched = self.launched.values().filter(|it| it.key == key);
        match launched.any(|it| !matches!(it.program, Program::Ended)) {
            true => json!({"ok": true, "mode": MODE, "status": "wanted"}),
            false => closed(UNWANTED),
        }
    }

    /// Seat the session of a launch, whose client runs. A session that has the seat already
    /// is one whose tool server was killed: this is its client's next one.
    fn sit(&mut self, key: &str, reply: R, now: Instant) -> Vec<Answer<R>> {
        let known = Faction::ALL.into_iter().find(|faction| {
            let launched = self.launched.get(&faction.index());
            launched.is_some_and(|it| it.key == key && it.program.open().is_some())
        });
        let Some(faction) = known else {
            let why = "The table did not start this session's client, or wants it no more.";
            return vec![(reply, refused(why.into()))];
        };
        let mut answers = self.leave_seat(faction);
        let joining = Joining {
            identity: None,
            session: None,
        };
        let id = match self.seats.claim(&faction, joining, now) {
            Ok(id) => id,
            Err(_) => unreachable!("A launched seat that nobody holds"),
        };
        self.sessions.push(Session {
            id: id.clone(),
            set_aside: None,
            briefed: false,
        });
        if let Some(launched) = self.launched.get_mut(&faction.index()) {
            launched.sat = true;
        }
        let joined = json!({"ok": true, "mode": MODE, "status": "joined", "player": id});
        answers.push((reply, joined));
        answers
    }

    /// The session that holds `faction`'s seat leaves it handed over.
    fn leave_seat(&mut self, faction: Faction) -> Vec<Answer<R>> {
        let Holder::Session(id) = self.seats.holder(&faction) else {
            return Vec::new();
        };
        let left = self.seats.leave(&id);
        self.ended(left, "Its client ended.")
    }

    /// A launched client that ended may not have let its session leave. Its seat stays
    /// handed over, and its decision open.
    fn release_ended(&mut self, hung_up: &impl Fn(&R) -> bool) {
        for faction in Faction::ALL {
            let Some(launched) = self.launched.get_mut(&faction.index()) else {
                continue;
            };
            if launched.program.open().is_some_and(hung_up) {
                launched.program = Program::Ended;
                // Its wait's connection ended with the client.
                drop(self.leave_seat(faction));
            }
        }
    }

    fn choose(
        &mut self,
        id: &str,
        revision: u64,
        choice: &str,
        table: &mut impl Table,
    ) -> Result<(Chosen, Standing), String> {
        // A choice held earlier, this session's or another's, comes first.
        self.settle(table);
        let chosen = Chosen {
            id: choice.to_owned(),
            label: table
                .game()
                .choices()
                .into_iter()
                .find(|offered| offered.id == choice)
                .map_or_else(|| choice.to_owned(), |offered| offered.label),
        };
        let mut rules = Rules {
            table,
            set_aside: None,
        };
        let submitted = self
            .seats
            .submit(id, revision, chosen.clone(), &mut rules, |standing| {
                let standing = match standing {
                    Accepted::Applied => Standing::Applied,
                    Accepted::Held => Standing::Held,
                };
                (chosen.clone(), standing)
            });
        let set_aside = rules.set_aside;
        self.keep_aside(set_aside);
        match submitted {
            Submitted::Applied(submission) | Submitted::Held(submission) => Ok(submission),
            Submitted::Refused(refusal) => Err(why(&refusal)),
        }
    }

    /// Answer a submission at once with how it stands, or, when it waits too (`then`) and
    /// its own next decision is not there to tell, hold its wait.
    fn submitted(
        &mut self,
        (id, reply): (&str, R),
        faction: Faction,
        submitted: Result<(Chosen, Standing), String>,
        then: Then,
        table: &mut impl Table,
        now: Instant,
    ) -> Vec<Answer<R>> {
        let decision = self.decision(faction, Turn::observed(&table.observation()));
        let (status, error, following) = match submitted {
            Ok(submission) => (submission.1.word(), None, Some(submission)),
            Err(reason) => ("refused", Some(reason), None),
        };
        let mut answers = Vec::new();
        match self
            .seats
            .after_submit(id, reply, following, then, decision, now)
        {
            AfterSubmit::Waiting { replaced } => {
                answers.extend(replaced.map(|older| (older, replaced_by(id))));
            }
            AfterSubmit::Answer(reply) => {
                answers.push((reply, self.answer(id, faction, status, error, table)));
            }
        }
        answers.extend(self.poll(table, self.hung_up, now));
        answers
    }

    /// Apply the held choices whose moment has come, and release those the match has
    /// passed or the rules now refuse.
    fn settle(&mut self, table: &mut impl Table) {
        let mut rules = Rules {
            table,
            set_aside: None,
        };
        let _ = self.seats.settle(&mut rules, |(_, standing), outcome| {
            *standing = match outcome {
                Outcome::Applied => Standing::Applied,
                Outcome::Released => Standing::Released,
            };
        });
        let set_aside = rules.set_aside;
        self.keep_aside(set_aside);
    }

    fn keep_aside(&mut self, set_aside: Option<(Faction, u64)>) {
        if let Some((faction, revision)) = set_aside
            && let Holder::Session(id) = self.seats.holder(&faction)
            && let Some(session) = self.session_mut(&id)
        {
            session.set_aside = Some(revision);
        }
    }

    fn session_mut(&mut self, id: &str) -> Option<&mut Session> {
        self.sessions.iter_mut().find(|known| known.id == id)
    }

    /// The revision of `faction`'s own decision that its session may be told of.
    fn decision(&self, faction: Faction, turn: Turn) -> Option<u64> {
        let id = match self.seats.holder(&faction) {
            Holder::Session(id) => Some(id),
            _ => None,
        };
        decision_for(&self.sessions, id.as_deref(), faction, turn)
    }

    /// What there is for `faction`'s session as it waits.
    fn pending(&self, faction: Faction, turn: Turn) -> Pending {
        self.decision(faction, turn)
            .map_or(Pending::Nothing, Pending::Decision)
    }

    /// An answer that is not a wait's: how the request went, with the view.
    fn answer(
        &mut self,
        id: &str,
        faction: Faction,
        status: &str,
        error: Option<String>,
        table: &impl Table,
    ) -> Value {
        let released = self.seats.read(id, None);
        let mut answer = self.view_answer(id, faction, status, &table.observation(), table);
        if let Some(error) = error {
            answer["ok"] = json!(false);
            answer["error"] = json!(error);
        }
        if !released.is_empty() {
            answer["released"] = released
                .iter()
                .map(|released| {
                    json!({"id": released.choice.id, "label": released.choice.label, "reason": unapplied(released)})
                })
                .collect();
        }
        answer
    }

    fn view_answer(
        &mut self,
        id: &str,
        faction: Faction,
        status: &str,
        seen: &Observation,
        table: &impl Table,
    ) -> Value {
        let mut answer = json!({
            "ok": true, "mode": MODE, "status": status, "player": id,
            "view": View::of(seen, table.reports(), table.proclamations(), faction, self.players()),
        });
        if let Some(session) = self.session_mut(id)
            && (!std::mem::replace(&mut session.briefed, true) || status == "observed")
        {
            answer["brief"] = json!(Brief::of(seen, faction));
        }
        answer
    }
}

/// The revision of `faction`'s own decision that its session `id` may be told of.
fn decision_for(
    sessions: &[Session],
    id: Option<&str>,
    faction: Faction,
    turn: Turn,
) -> Option<u64> {
    let revision = turn.revision;
    let set_aside = id.is_some_and(|id| {
        sessions
            .iter()
            .any(|known| known.id == id && known.set_aside == Some(revision))
    });
    (turn.decides == Some(faction) && !set_aside).then_some(revision)
}

const MODE: &str = "faction";
const UNWANTED: &str = "The table wants no such client now.";

fn refused(reason: String) -> Value {
    json!({"ok": false, "mode": MODE, "status": "refused", "error": reason})
}

/// The answer to a session that ended, and to any later request of its identity.
pub fn closed(reason: &str) -> Value {
    json!({"ok": true, "mode": MODE, "status": "closed", "reason": reason})
}

fn replaced_by(player: &str) -> Value {
    json!({
        "ok": true, "mode": MODE, "status": "replaced", "player": player,
        "reason": "A newer wait of this session took this one's place.",
    })
}

/// Say in the answer to a wait that followed a submission how the submission stands.
fn said_of(answer: &mut Value, following: Option<(Chosen, Standing)>) {
    if let Some((chosen, standing)) = following {
        answer["choice"] =
            json!({"id": chosen.id, "label": chosen.label, "status": standing.word()});
    }
}

fn why(refusal: &Refusal) -> String {
    match refusal {
        Refusal::Unseated => "No session of that identity holds a seat.".into(),
        Refusal::Stale { current } => {
            format!("Stale: the match is at revision {current}. Choose again from this view.")
        }
        Refusal::Game(reason) => reason.clone(),
    }
}

fn unapplied(released: &Released<Chosen>) -> String {
    let why = match &released.why {
        Refusal::Stale { .. } => "the match moved on before it could be applied.",
        Refusal::Unseated => "its session had ended.",
        Refusal::Game(reason) => reason,
    };
    format!("{} was not applied: {why}", released.choice.label)
}
