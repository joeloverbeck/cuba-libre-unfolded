//! The official clients on this computer, each in a window that nobody has to look at.

use super::agents::Became;
use super::launch::{Launch, Rooms};
use super::profile::{GAME, MARKER};
use super::why::{self, Refused};
use std::path::{Path, PathBuf};
use std::time::Duration;
use unfolded_client_launch::{Client, Launcher, Machine, start_of};
use unfolded_client_terminals::{Arriving, Heard, Missing, NotWoken, Terminals, Window};

/// How long a client may take to have its tools and show its prompt.
const TO_ARRIVE: Duration = Duration::from_secs(60);

/// How long its session may take to call the table's tools after a wake attempt; with
/// [`TO_ARRIVE`], the total limit from window opening on a new launch.
const TO_CALL: Duration = Duration::from_secs(180);

/// How long a session may be at work before it is told to go on.
const TO_BE_IDLE: Duration = Duration::from_secs(90);

/// Whether an attempt has been given up.
pub type Stopped<'a> = &'a (dyn Fn() -> bool + Sync);

/// What the table asks of the clients.
pub trait Clients: Send + Sync + 'static {
    /// End every client that an earlier table of this save left behind. It is asked once,
    /// before the first start and once no other table can be running one there.
    fn clear(&self, rooms: &Rooms);

    /// Start the client of `launch`, and come back once its session has called the table, or
    /// with why it does not. This takes a while. Once `stopped` says so it gives up, and what
    /// it says goes nowhere.
    fn start(&self, launch: &Launch, stopped: Stopped) -> Result<(), Refused>;

    /// Have the session of `launch`, whose client runs, go on once it has ended its turn, and
    /// come back once it has called the table, or with why it does not. It takes a while, and
    /// gives up as [`start`](Self::start) does.
    fn wake(&self, launch: &Launch, stopped: Stopped) -> Became;

    /// Come back once the client of `launch`, which the table wants no more, has ended.
    fn end(&self, launch: &Launch);
}

/// The clients of this computer that are signed in for the game.
pub struct Official {
    launcher: Launcher,
    /// This program, which a window runs for a client and a client runs for its tools.
    program: PathBuf,
}

/// What checks and starts the clients that have their homes in the game's `data` directory.
pub(super) fn launcher(data: &Path) -> Launcher {
    Launcher {
        game: GAME,
        machine: Machine::this(data),
    }
}

impl Official {
    pub fn new(data: &Path, program: PathBuf) -> Self {
        Self {
            launcher: launcher(data),
            program,
        }
    }

    /// Hear the first call that the session of `launch` makes after a wake attempt, or why
    /// none comes.
    fn first_call(
        &self,
        terminals: &Terminals,
        launch: &Launch,
        arriving: &Arriving,
        stopped: Stopped,
    ) -> Result<(), Refused> {
        let client = launch.client;
        let mut came = Ok(());
        let mut hear = |heard| match heard {
            Heard::Ended => came = Err(reason(launch, why::gone)),
            Heard::Silent => came = Err(why::silent(&self.launcher.readiness(client))),
            _ => {}
        };
        terminals.first_call(arriving, TO_CALL, stopped, &mut hear);
        came
    }
}

/// One of the things to say of a client.
type Says = fn(Client) -> Refused;

/// Why the client of `launch` has ended: what its window's program said, or else that it has
/// `ended`.
fn reason(launch: &Launch, ended: Says) -> Refused {
    launch.reason().unwrap_or_else(|| ended(launch.client))
}

impl Clients for Official {
    fn clear(&self, rooms: &Rooms) {
        Terminals::of(&rooms.save).end();
    }

    fn start(&self, launch: &Launch, stopped: Stopped) -> Result<(), Refused> {
        let client = launch.client;
        // The window's program asks this again, and prepares more than this looks at.
        let found = self.launcher.readiness(client);
        if !found.ready() {
            return Err(why::not_ready(&found));
        }
        if stopped() {
            return Ok(());
        }
        let terminals = Terminals::of(&launch.terminals);
        let start = start_of(&launch.folder);
        let opened = terminals.open(&Window {
            seat: &launch.window,
            client,
            start,
            folder: &launch.folder,
            launcher: &launch.command(&self.program, start),
            marker: MARKER,
        });
        let arriving = opened.map_err(|error| why::no_window(&error))?;
        match terminals.arrive_and_wait_for_call(
            &arriving,
            TO_ARRIVE,
            TO_ARRIVE + TO_CALL,
            stopped,
            &mut |_| {},
        ) {
            Some(Heard::Called) | None => Ok(()),
            Some(Heard::Ended) => Err(reason(launch, why::ended)),
            Some(Heard::NotReady(Missing::Tools)) => Err(why::no_tools(client)),
            Some(Heard::NotReady(_)) => Err(why::not_up(client)),
            Some(Heard::Silent) => Err(why::silent(&self.launcher.readiness(client))),
            Some(_) => Err(why::not_up(client)),
        }
    }

    fn wake(&self, launch: &Launch, stopped: Stopped) -> Became {
        let terminals = Terminals::of(&launch.terminals);
        let client = launch.client;
        match terminals.wake_when_idle(&launch.window, client, GAME.returning, TO_BE_IDLE, stopped)
        {
            Ok(arriving) => self
                .first_call(&terminals, launch, &arriving, stopped)
                .into(),
            Err(NotWoken::Cancelled) => Became::Called,
            Err(NotWoken::Busy) => Became::AtWork(why::at_work(&self.launcher.readiness(client))),
            Err(NotWoken::Gone) => Became::Failed(reason(launch, why::gone)),
            Err(_) => Became::Failed(reason(launch, why::gone)),
        }
    }

    fn end(&self, launch: &Launch) {
        let terminals = Terminals::of(&launch.terminals);
        if terminals.is_open(&launch.window) {
            // The window's own program closes it as well, once the table has told it.
            terminals.close(std::slice::from_ref(&launch.window));
        }
    }
}
