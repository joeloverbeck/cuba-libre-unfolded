//! The agents of one running table: what it started, on a thread each, and what became of
//! each start. The table decides what follows; this starts nothing on its own.

use super::launch::{Launch, Rooms};
use super::official::{Clients, Official};
use super::why::{self, Refused};
use crate::Faction;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Once, PoisonError};
use unfolded_client_launch::Client;

/// What became of a start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Became {
    /// Its session called the table.
    Called,
    /// No client runs, or it is of no use: nobody will sit there.
    Failed(Refused),
    /// Its client runs, and nothing has come of it. It may still sit down.
    Silent(Refused),
}

/// What became of the start of `faction`'s agent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct News {
    pub faction: Faction,
    pub became: Became,
}

/// One start, which is given up when its faction is taken back.
struct Attempt {
    client: Client,
    given_up: Arc<AtomicBool>,
}

type Mail = Arc<Mutex<Vec<(Arc<AtomicBool>, News)>>>;

pub struct Agents {
    rooms: Rooms,
    clients: Arc<dyn Clients>,
    attempts: [Option<Attempt>; 4],
    mail: Mail,
    cleared: Arc<Once>,
}

impl Agents {
    /// The agents of the table of `rooms`, played by `clients`.
    pub fn new(rooms: Rooms, clients: Arc<dyn Clients>) -> Self {
        Self {
            rooms,
            clients,
            attempts: [const { None }; 4],
            mail: Mail::default(),
            cleared: Arc::new(Once::new()),
        }
    }

    /// The official clients that are signed in for the game in `rooms`, with `program`, this
    /// one, for their windows and tools.
    pub fn official(rooms: Rooms, program: PathBuf) -> Self {
        let clients = Official::new(&rooms.data, program);
        Self::new(rooms, Arc::new(clients))
    }

    pub fn rooms(&self) -> &Rooms {
        &self.rooms
    }

    /// The client that was last started for `faction`, while it is handed over.
    pub fn client(&self, faction: Faction) -> Option<Client> {
        let attempt = self.attempts[faction.index()].as_ref();
        attempt.map(|attempt| attempt.client)
    }

    /// Start `client` for `faction`, in place of any start before. The session that sits must
    /// have the key that is returned. What becomes of it is [news](Self::news), and `wake` is
    /// called when there is some.
    ///
    /// The table listens at its [socket](Rooms::socket) before it asks this.
    pub fn start(
        &mut self,
        faction: Faction,
        client: Client,
        wake: impl FnOnce() + Send + 'static,
    ) -> Result<String, Refused> {
        self.give_up(faction);
        let launch =
            Launch::new(&self.rooms, faction, client).map_err(|error| why::no_file(&error))?;
        let key = launch.key.clone();
        let given_up = Arc::new(AtomicBool::new(false));
        let attempt = Attempt {
            client,
            given_up: Arc::clone(&given_up),
        };
        let (clients, mail) = (Arc::clone(&self.clients), Arc::clone(&self.mail));
        let (cleared, rooms) = (Arc::clone(&self.cleared), self.rooms.clone());
        let run = move || {
            // Every other start waits here until it is done, so it ends no client of this
            // table's.
            cleared.call_once(|| clients.clear(&rooms));
            let stopped = || given_up.load(Ordering::SeqCst);
            let became = match clients.start(&launch, &stopped) {
                Ok(()) => Became::Called,
                Err(why) if why.client_runs => Became::Silent(why),
                Err(why) => Became::Failed(why),
            };
            letters(&mail).push((given_up, News { faction, became }));
            wake();
        };
        std::thread::Builder::new()
            .name(format!("{} agent", faction.slug()))
            .spawn(run)
            .map_err(|error| why::no_file(&error))?;
        self.attempts[faction.index()] = Some(attempt);
        Ok(key)
    }

    /// The human plays `faction` again: nothing comes of its start any more.
    pub fn give_up(&mut self, faction: Faction) {
        if let Some(attempt) = self.attempts[faction.index()].take() {
            attempt.given_up.store(true, Ordering::SeqCst);
        }
    }

    /// Whether there is [news](Self::news).
    pub fn has_news(&self) -> bool {
        !letters(&self.mail).is_empty()
    }

    /// What became of the starts since this was last asked, but for those given up.
    pub fn news(&mut self) -> Vec<News> {
        std::mem::take(&mut *letters(&self.mail))
            .into_iter()
            .filter(|(given_up, _)| !given_up.load(Ordering::SeqCst))
            .map(|(_, news)| news)
            .collect()
    }
}

impl Drop for Agents {
    fn drop(&mut self) {
        Faction::ALL.into_iter().for_each(|it| self.give_up(it));
    }
}

fn letters(mail: &Mail) -> MutexGuard<'_, Vec<(Arc<AtomicBool>, News)>> {
    mail.lock().unwrap_or_else(PoisonError::into_inner)
}
