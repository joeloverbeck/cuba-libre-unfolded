//! The agents that the table starts itself (unfolded-tabletop#304): an official client,
//! Claude Code or Codex, in one faction's seat, on the owner's subscription and without a
//! terminal or a pasted line. Without Bevy.
//!
//! - **Starting.** [`Agents::start`] writes a [`Launch`] for a hand-over and starts its
//!   client on a thread, through [`Clients`]: the one real kind is [`Official`], and the
//!   others are the tests'. What becomes of it comes back as [`News`].
//! - **Sitting.** The client's window runs this program again, and the client runs it for its
//!   tools ([`run_again`]). Both read the launch's file. The session sits at
//!   the faction seat host by the launch's key (`faction_seats`, "Two ways to a seat"), and
//!   its model is told neither the key nor its identity.
//! - **Recovering.** [`Agents::wake`] has a silent session go on, and a second
//!   [`Agents::start`] puts a fresh one of the same client in its place.
//! - **Ending.** The window's program keeps a request open at the table for as long as the
//!   client may run. Its answer, or the table's end however that comes, closes that client
//!   and no other. What a table that was killed could still leave is cleared when its save's
//!   next table first starts an agent ([`Clients::clear`]).
//!
//! The clients' homes, the sessions' folders and their records lie in the game's data
//! directory. No client can say whether the account allows charges past the plan, so the
//! owner confirms that once for each version ([`Step`]).

mod agents;
mod launch;
mod official;
mod once;
mod profile;
mod tools;
mod why;

pub use agents::{Agents, Asked, Became, News};
pub use launch::{Launch, Rooms, run_again};
pub use official::{Clients, Official, Stopped};
pub use once::{Step, take_step};
pub use profile::{GAME, MARKER};
pub use tools::{Call, Past, ROOM, Seat};
pub use unfolded_client_launch::{Client, Start};
pub use why::{Refused, not_kept};
