//! The official clients on this computer, each in a window that nobody has to look at.

use super::launch::{Launch, Rooms};
use super::profile::{GAME, MARKER};
use super::why::{self, Refused};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use unfolded_client_launch::{Client, Launcher, Machine, start_of};
use unfolded_client_terminals::{Arriving, Heard, Missing, Terminals, Window};

/// How long a client may take to have its tools and show its prompt.
const TO_ARRIVE: Duration = Duration::from_secs(60);

/// How long its session may take from there to its first call of the table's tools.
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

    /// Have the session of `launch` go on, whose client runs and which has ended its turn, and
    /// come back once it has called the table, or with why it does not. It takes a while, and
    /// gives up as [`start`](Self::start) does.
    fn wake(&self, launch: &Launch, stopped: Stopped) -> Result<(), Refused>;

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

    /// Hear the first call that the session of `launch` makes from now on, or why none comes.
    /// A client that ends without a reason of its own has `ended`.
    fn first_call(
        &self,
        launch: &Launch,
        arriving: &Arriving,
        patience: Duration,
        ended: Says,
        stopped: Stopped,
    ) -> Result<(), Refused> {
        let client = launch.client;
        let mut came = Ok(());
        let mut hear = |heard| match heard {
            Heard::Ended => came = Err(reason(launch, ended)),
            Heard::Silent => came = Err(self.stalled(client, why::silent)),
            _ => {}
        };
        Terminals::of(&launch.terminals).first_call(arriving, patience, stopped, &mut hear);
        came
    }

    /// Why a session whose client runs does not go on: what the checks before play find
    /// missing by now, such as a sign-in, or else what it `looks` like. What the client shows
    /// in its window is no evidence here.
    fn stalled(&self, client: Client, looks: Says) -> Refused {
        let found = self.launcher.readiness(client);
        match found.ready() {
            true => looks(client),
            false => why::stopped(&found),
        }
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
        let mut came = Ok(());
        let mut hear = |heard| match heard {
            Heard::Ended => came = Err(reason(launch, why::ended)),
            Heard::NotReady(Missing::Tools) => came = Err(why::no_tools(client)),
            Heard::NotReady(_) => came = Err(why::not_up(client)),
            _ => {}
        };
        terminals.arrive(&arriving, TO_ARRIVE, &stopped, &mut hear);
        came?;
        let patience = TO_ARRIVE + TO_CALL;
        self.first_call(launch, &arriving, patience, why::ended, stopped)
    }

    fn wake(&self, launch: &Launch, stopped: Stopped) -> Result<(), Refused> {
        let terminals = Terminals::of(&launch.terminals);
        let (window, client) = (launch.window.as_str(), launch.client);
        let since = Instant::now();
        while !terminals.is_idle(window, client) {
            if stopped() {
                return Ok(());
            }
            if !terminals.is_open(window) {
                return Err(reason(launch, why::gone));
            }
            if since.elapsed() >= TO_BE_IDLE {
                return Err(self.stalled(client, why::at_work));
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        if stopped() {
            return Ok(());
        }
        let arriving = terminals.wake(window, client, GAME.returning);
        let arriving = arriving.ok_or_else(|| why::gone(client))?;
        self.first_call(launch, &arriving, TO_CALL, why::gone, stopped)
    }

    fn end(&self, launch: &Launch) {
        let terminals = Terminals::of(&launch.terminals);
        if terminals.is_open(&launch.window) {
            // The window's own program closes it as well, once the table has told it.
            terminals.close(std::slice::from_ref(&launch.window));
        }
    }
}
