//! The official clients on this computer, each in a window that nobody has to look at.

use super::launch::{Launch, Rooms};
use super::profile::{GAME, MARKER};
use super::why::{self, Refused};
use std::path::{Path, PathBuf};
use std::time::Duration;
use unfolded_client_launch::{Launcher, Machine, start_of};
use unfolded_client_terminals::{Heard, Missing, Terminals, Window};

/// How long a client may take to have its tools and show its prompt.
const TO_ARRIVE: Duration = Duration::from_secs(60);

/// How long its session may take from there to its first call of the table's tools.
const TO_CALL: Duration = Duration::from_secs(180);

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
        let ended = || launch.reason().unwrap_or_else(|| why::ended(client));
        let mut came = Ok(());
        let mut hear = |heard| match heard {
            Heard::Ended => came = Err(ended()),
            Heard::NotReady(Missing::Tools) => came = Err(why::no_tools(client)),
            Heard::NotReady(_) => came = Err(why::not_up(client)),
            Heard::Silent => came = Err(why::silent(client)),
            _ => {}
        };
        terminals.arrive(&arriving, TO_ARRIVE, &stopped, &mut hear);
        came?;
        let mut came = Ok(());
        let mut hear = |heard| match heard {
            Heard::Ended => came = Err(ended()),
            Heard::Silent => came = Err(why::silent(client)),
            _ => {}
        };
        terminals.first_call(&arriving, TO_ARRIVE + TO_CALL, &stopped, &mut hear);
        came
    }
}
