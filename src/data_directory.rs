//! Where the game keeps its data on this computer: the private cards, the saves, and the homes
//! and sessions of the agents that it starts (`agent_clients`).

use std::path::PathBuf;

/// `cuba-libre-unfolded` in `$XDG_DATA_HOME`, or in `~/.local/share`. `None` where neither
/// is an absolute path.
pub fn here() -> Option<PathBuf> {
    let set = |name| std::env::var_os(name).map(PathBuf::from);
    set("XDG_DATA_HOME")
        .filter(|path| path.is_absolute())
        .or_else(|| set("HOME").map(|home| home.join(".local/share")))
        .filter(|path| path.is_absolute())
        .map(|data| data.join("cuba-libre-unfolded"))
}
