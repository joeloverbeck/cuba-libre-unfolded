//! A table that runs, with its frames on a thread, for sessions that it launches: the
//! game's own host, save and transport, and no window.
use cuba_libre_unfolded::{
    Faction, Game,
    agent_clients::Rooms,
    faction_seats::{Answer, Host, Table, closed},
    reports::Report,
    save::{Proclamation, Session},
};
use std::{
    path::Path,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};
use unfolded_agent_transport::{Protocol, Reply, Transport};

struct Words;
impl Protocol for Words {
    fn players(&self) -> &str {
        "Faction seats"
    }
    fn closed(&self) -> String {
        closed("The table closed.").to_string()
    }
}

/// The table a session plays at: a real save, and whether the table is still.
pub struct Room {
    pub session: Session,
    pub settled: bool,
    /// Every choice that a session made and the save took.
    pub commits: Vec<(Faction, String)>,
}

impl Table for Room {
    fn game(&self) -> &Game {
        self.session.game()
    }
    fn reports(&self) -> Vec<Report> {
        self.session.reports()
    }
    fn proclamations(&self) -> &[Proclamation] {
        self.session.proclamations()
    }
    fn settled(&self) -> bool {
        self.settled
    }
    fn commit(&mut self, faction: Faction, revision: u64, choice: &str) -> Result<(), String> {
        let submitted = self.session.submit(faction, revision, choice);
        submitted.map_err(|refused| refused.to_string())?;
        self.commits.push((faction, choice.to_owned()));
        Ok(())
    }
    fn publish(
        &mut self,
        faction: Faction,
        revision: u64,
        card: u8,
        text: &str,
    ) -> Result<(), String> {
        let published = self.session.publish(faction, revision, card, text);
        published.map_err(|refused| refused.to_string())
    }
}

/// What the human does between two frames.
type Human = Box<dyn FnOnce(&mut Host<Reply>, &mut Room) + Send>;

pub struct AgentTable {
    human: Option<mpsc::Sender<Human>>,
    frames: Option<thread::JoinHandle<()>>,
    /// Whether it says that it closes. Otherwise it is gone without a word, as when its
    /// program is killed.
    pub orderly: bool,
}

pub fn send(answers: Vec<Answer<Reply>>) {
    for (reply, answer) in answers {
        reply.send(answer.to_string());
    }
}

impl AgentTable {
    pub fn open(rooms: &Rooms, session: Session) -> Self {
        rooms.make().unwrap();
        Self::at(&rooms.socket(), session)
    }
    /// A table whose sessions join at `socket`.
    pub fn at(socket: &Path, session: Session) -> Self {
        let transport = Transport::open(socket, Words, None).unwrap();
        let (human, asked) = mpsc::channel::<Human>();
        let frames = thread::spawn(move || {
            let mut room = Room {
                session,
                settled: true,
                commits: Vec::new(),
            };
            let mut host = Host::with_hung_up(Reply::hung_up);
            loop {
                match asked.recv_timeout(Duration::from_millis(5)) {
                    Ok(act) => act(&mut host, &mut room),
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
                let now = Instant::now();
                for incoming in transport.take() {
                    send(host.receive(&incoming.line, incoming.reply, &mut room, now));
                }
                send(host.poll(&mut room, Reply::hung_up, now));
            }
        });
        Self {
            human: Some(human),
            frames: Some(frames),
            orderly: true,
        }
    }
    /// What `act` finds between two frames.
    pub fn human<T: Send + 'static>(
        &self,
        act: impl FnOnce(&mut Host<Reply>, &mut Room) -> T + Send + 'static,
    ) -> T {
        let (done, found) = mpsc::channel();
        let act: Human = Box::new(move |host, room| done.send(act(host, room)).unwrap());
        self.human.as_ref().unwrap().send(act).unwrap();
        found.recv().unwrap()
    }
    /// Whether `sees` comes true within `patience`.
    pub fn comes(
        &self,
        patience: Duration,
        sees: impl Fn(&mut Host<Reply>, &mut Room) -> bool + Clone + Send + 'static,
    ) -> bool {
        let end = Instant::now() + patience;
        while !self.human(sees.clone()) {
            if Instant::now() > end {
                return false;
            }
        }
        true
    }
}

impl Drop for AgentTable {
    fn drop(&mut self) {
        if self.orderly && !thread::panicking() {
            self.human(|host, _| send(host.close("The table closed.")));
        }
        drop(self.human.take());
        let ended = self.frames.take().unwrap().join();
        if !thread::panicking() {
            ended.unwrap();
        }
    }
}
