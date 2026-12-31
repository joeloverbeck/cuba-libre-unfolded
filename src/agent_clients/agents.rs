//! The agents of one running table: what it started or woke, on a thread each, and what
//! became of that. The table decides what follows; this starts and wakes nothing on its own.

use super::launch::{Launch, Rooms};
use super::official::{Clients, Official, Stopped};
use super::why::{self, Refused};
use crate::Faction;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Once, PoisonError};
use std::time::{Duration, Instant};
use unfolded_client_launch::Client;

/// What the table asked for a faction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    /// The first start of an agent for a faction that was the human's.
    HandOver,
    /// The start of another session in place of the one before it.
    StartFresh,
    /// That its silent session goes on.
    Wake,
}

/// What became of that.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Became {
    /// Its session called the table.
    Called,
    /// No client runs, or it is of no use: nobody will sit there.
    Failed(Refused),
    /// Its client runs, and nothing has come of it. It may still sit down.
    Silent(Refused),
    /// Its session was to go on, and its client did not come back to its prompt, so it was
    /// told nothing.
    AtWork(Refused),
}

impl From<Result<(), Refused>> for Became {
    fn from(called: Result<(), Refused>) -> Self {
        match called {
            Ok(()) => Self::Called,
            Err(why) if why.client_runs => Self::Silent(why),
            Err(why) => Self::Failed(why),
        }
    }
}

/// What became of what was `asked` for `faction`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct News {
    pub faction: Faction,
    pub asked: Asked,
    pub became: Became,
}

/// The agent that was last started for a faction, while the faction is handed over.
struct Agent {
    launch: Launch,
    since: Instant,
    /// What the human last asked for it, and when.
    asked: (Asked, Instant),
    /// What a thread does for it now.
    work: Option<Work>,
    /// Whether its start was given up for silent, and the table has not heard from its
    /// session since.
    unheard: bool,
    /// Whether it was to be told to go on since the table last heard from it. One whose client
    /// did not come back to its prompt was told nothing, and does not count.
    woken: bool,
}

/// What a thread does for an agent. It is given up as this is dropped, and nothing is heard
/// of it from then on.
struct Work {
    asked: Asked,
    given_up: Arc<AtomicBool>,
}

impl Drop for Work {
    fn drop(&mut self) {
        self.given_up.store(true, Ordering::SeqCst);
    }
}

type Mail = Arc<Mutex<Vec<(Arc<AtomicBool>, News)>>>;

pub struct Agents {
    rooms: Rooms,
    clients: Arc<dyn Clients>,
    agents: [Option<Agent>; 4],
    /// Each faction's last launch, whose client may still be closing. A start holds it, so
    /// that they follow one another.
    last: [Arc<Mutex<Option<Launch>>>; 4],
    mail: Mail,
    cleared: Arc<Once>,
}

impl Agents {
    /// The agents of the table of `rooms`, played by `clients`.
    pub fn new(rooms: Rooms, clients: Arc<dyn Clients>) -> Self {
        Self {
            rooms,
            clients,
            agents: [const { None }; 4],
            last: Default::default(),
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
        self.agent(faction).map(|it| it.launch.client)
    }

    fn agent(&self, faction: Faction) -> Option<&Agent> {
        self.agents[faction.index()].as_ref()
    }

    /// How long ago `faction`'s agent was started, when its start was given up for silent and
    /// the table has not [heard](Self::heard) from it since.
    pub fn unheard(&self, faction: Faction, now: Instant) -> Option<Duration> {
        let agent = self.agent(faction).filter(|it| it.unheard)?;
        Some(now.saturating_duration_since(agent.since))
    }

    /// What was last asked for `faction`'s agent, and when.
    pub fn asked(&self, faction: Faction) -> Option<(Asked, Instant)> {
        self.agent(faction).map(|it| it.asked)
    }

    /// Whether `faction`'s agent is being told to go on.
    pub fn waking(&self, faction: Faction) -> bool {
        let work = self.agent(faction).and_then(|it| it.work.as_ref());
        work.is_some_and(|it| it.asked == Asked::Wake)
    }

    /// Whether it was to be told so since the table last [heard](Self::heard) from it, and its
    /// client did not stay away from its prompt.
    pub fn woken(&self, faction: Faction) -> bool {
        self.agent(faction).is_some_and(|it| it.woken)
    }

    /// Start `client` for `faction`, in place of any agent before, whose client has closed
    /// first. The session that sits must have the key that is returned. What becomes of it is
    /// [news](Self::news), and `ring` is called when there is some. When this fails, nothing
    /// has changed.
    ///
    /// The table listens at its [socket](Rooms::socket) before it asks this.
    pub fn start(
        &mut self,
        faction: Faction,
        client: Client,
        now: Instant,
        ring: impl FnOnce() + Send + 'static,
    ) -> Result<String, Refused> {
        let launch =
            Launch::new(&self.rooms, faction, client).map_err(|error| why::no_file(&error))?;
        let key = launch.key.clone();
        let asked = match self.agent(faction) {
            Some(_) => Asked::StartFresh,
            None => Asked::HandOver,
        };
        let last = Arc::clone(&self.last[faction.index()]);
        let (clients, cleared) = (Arc::clone(&self.clients), Arc::clone(&self.cleared));
        let (rooms, starts) = (self.rooms.clone(), launch.clone());
        let work = self.work(faction, asked, ring, move |stopped| {
            // Every other start waits here until it is done, so it ends no client of this
            // table's.
            cleared.call_once(|| clients.clear(&rooms));
            // Both would use one home, where a client that closes can undo what the launch of
            // another has just written. Another faction's client is not waited for, though
            // every one of Claude Code's has the same home.
            let mut last = last.lock().unwrap_or_else(PoisonError::into_inner);
            if stopped() {
                return Became::Called;
            }
            if let Some(before) = last.take() {
                clients.end(&before);
            }
            if stopped() {
                return Became::Called;
            }
            *last = Some(starts.clone());
            clients.start(&starts, stopped).into()
        })?;
        self.agents[faction.index()] = Some(Agent {
            launch,
            since: now,
            asked: (asked, now),
            work: Some(work),
            unheard: false,
            woken: false,
        });
        Ok(key)
    }

    /// Have the session of `faction`'s agent go on, whose client runs. What becomes of that
    /// is [news](Self::news), and `ring` is called when there is some. Nothing is done while
    /// something else is under way for it.
    pub fn wake(
        &mut self,
        faction: Faction,
        now: Instant,
        ring: impl FnOnce() + Send + 'static,
    ) -> Result<(), Refused> {
        let idle = self.agent(faction).filter(|it| it.work.is_none());
        let Some(launch) = idle.map(|it| it.launch.clone()) else {
            return Ok(());
        };
        let clients = Arc::clone(&self.clients);
        let work = self.work(faction, Asked::Wake, ring, move |stopped| {
            clients.wake(&launch, stopped)
        })?;
        if let Some(agent) = &mut self.agents[faction.index()] {
            agent.work = Some(work);
            agent.asked = (Asked::Wake, now);
            agent.woken = true;
        }
        Ok(())
    }

    /// Do this on a thread, and put what becomes of it in the mail.
    fn work(
        &self,
        faction: Faction,
        asked: Asked,
        ring: impl FnOnce() + Send + 'static,
        does: impl FnOnce(Stopped) -> Became + Send + 'static,
    ) -> Result<Work, Refused> {
        let given_up = Arc::new(AtomicBool::new(false));
        let work = Work {
            asked,
            given_up: Arc::clone(&given_up),
        };
        let mail = Arc::clone(&self.mail);
        let run = move || {
            let became = does(&|| given_up.load(Ordering::SeqCst));
            let news = News {
                faction,
                asked,
                became,
            };
            letters(&mail).push((given_up, news));
            ring();
        };
        std::thread::Builder::new()
            .name(format!("{} agent", faction.slug()))
            .spawn(run)
            .map_err(|error| why::no_file(&error))?;
        Ok(work)
    }

    /// The table has heard from the session of `faction`'s agent, so it goes on.
    pub fn heard(&mut self, faction: Faction) {
        if let Some(agent) = &mut self.agents[faction.index()] {
            agent.unheard = false;
            agent.woken = false;
            drop(agent.work.take_if(|it| it.asked == Asked::Wake));
        }
    }

    /// The human plays `faction` again: nothing comes of its agent any more.
    pub fn give_up(&mut self, faction: Faction) {
        self.agents[faction.index()] = None;
    }

    /// Whether there is [news](Self::news).
    pub fn has_news(&self) -> bool {
        !letters(&self.mail).is_empty()
    }

    /// Whether there is queued [news](Self::news) from work that has not been given up.
    #[cfg(all(test, feature = "tabletop"))]
    pub(crate) fn has_live_news(&self) -> bool {
        letters(&self.mail)
            .iter()
            .any(|(given_up, _)| !given_up.load(Ordering::SeqCst))
    }

    /// What became of the starts and the wakes since this was last asked, but for those
    /// given up.
    pub fn news(&mut self) -> Vec<News> {
        let mail = std::mem::take(&mut *letters(&self.mail));
        let mut all = Vec::new();
        for (given_up, news) in mail {
            if given_up.load(Ordering::SeqCst) {
                continue;
            }
            // Only the work that an agent has now is not given up.
            if let Some(agent) = &mut self.agents[news.faction.index()] {
                agent.work = None;
                agent.woken &= !matches!(news.became, Became::AtWork(_));
                agent.unheard |=
                    news.asked != Asked::Wake && matches!(news.became, Became::Silent(_));
            }
            all.push(news);
        }
        all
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
