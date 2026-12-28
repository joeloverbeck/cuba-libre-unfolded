//! What Cuba Libre gives the official clients: each one's version, model and effort, the
//! lines that begin and continue a session, and what a session is told of its part.

use super::launch::Launch;
use crate::Faction;
use std::path::Path;
use unfolded_client_launch::{Example, Game, Pin};

/// What stands before the line to type in the window of a client that starts idle.
pub const MARKER: &str = "Type this line into its window: ";

/// To move a pin, change it here and have `tests/clients.rs` pass before that is merged. The
/// owner then confirms again that the account allows no charges past the plan.
pub const GAME: Game = Game {
    claude_code: Pin {
        version: "2.1.358",
        // The full name: an alias such as `opus` does not hold a seat to one model.
        model: "claude-opus-5-6",
        effort: "high",
    },
    codex: Pin {
        version: "0.180.0",
        model: "gpt-6.2-sol",
        effort: "high",
    },
    writer: "Cuba Libre",
    server: "cuba-libre",
    admission: "CUBA_LIBRE_ADMISSION",
    opening: "Take your seat: call look.",
    returning: "Go on with your match: call look.",
    examples,
};

/// Every faction's seat is of one kind: the same tools, and the same words but for its name.
fn examples(data: &Path) -> Vec<Example> {
    let launch = Launch::example(data);
    vec![Example {
        name: "faction",
        seat: launch.seat(Path::new("<cuba-libre>")),
    }]
}

/// What a session that plays `faction` is told before anything else.
pub(super) fn instructions(faction: Faction) -> String {
    include_str!("instructions.txt").replace("{FACTION}", faction.name())
}
