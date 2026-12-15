//! Where a faction's sessions run (#205): one small folder for each tool and the client
//! program, outside the checkout, in the data directory. The shared library writes them
//! (`unfolded_agent_players::folder`, which says what was measured of them). The places,
//! the instructions and what Claude Code may not read are Cuba Libre's. `cuba-tools
//! player-folders` writes them, and the line the human pastes names them.

use anyhow::{Context, Result};
use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};
use unfolded_agent_players::folder::{self, CODEX_WAIT, Folders};

/// The client program's name, as the instructions in the checkout write it.
pub const CLIENT: &str = "cuba-player";

/// The places in a data directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Places {
    data: PathBuf,
}

impl Places {
    pub fn of(data: &Path) -> Self {
        Self {
            data: data.to_owned(),
        }
    }

    /// In this computer's data directory: `cuba-libre-unfolded` in `$XDG_DATA_HOME`, or
    /// in `~/.local/share`.
    pub fn here() -> Option<Self> {
        let set = |name| std::env::var_os(name).map(PathBuf::from);
        set("XDG_DATA_HOME")
            .filter(|path| path.is_absolute())
            .or_else(|| set("HOME").map(|home| home.join(".local/share")))
            .filter(|path| path.is_absolute())
            .map(|data| Self::of(&data.join("cuba-libre-unfolded")))
    }

    /// The directory of the two tools' folders.
    pub fn folders(&self) -> PathBuf {
        self.data.join("player")
    }

    /// That directory for the pasted line, whose sheet holds three lines: `~` is the home.
    pub fn folders_in_short(&self) -> String {
        let folders = self.folders();
        std::env::var_os("HOME")
            .and_then(|home| Some(format!("~/{}", folders.strip_prefix(home).ok()?.display())))
            .unwrap_or_else(|| folders.display().to_string())
    }

    pub fn claude_code(&self) -> PathBuf {
        self.folders().join("claude-code")
    }

    pub fn codex(&self) -> PathBuf {
        self.folders().join("codex")
    }

    pub fn client(&self) -> PathBuf {
        self.data.join("client").join(CLIENT)
    }

    /// The player instructions, with the client's path in place of its name and the shared
    /// library's words for how Codex waits.
    pub fn instructions(&self) -> String {
        include_str!("../docs/player-instructions.md")
            .replace(CLIENT, &self.client().display().to_string())
            .replace("{CODEX_WAIT}", CODEX_WAIT)
    }

    /// Write both folders, deny Claude Code's file tools the saves and the checkout, and
    /// install the `built` client. A folder that holds anything else is refused first.
    /// The save holds the match's seed; Codex has no such denial, since one would take
    /// its client's permission away (#205).
    pub fn write(&self, built: &Path) -> Result<()> {
        let saves = self.data.join("saves");
        let mut unread = vec![saves.clone(), checkout()];
        // The launch instructions use this directory even with a separate XDG data home.
        if let Some(home) = std::env::var_os("HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
        {
            let documented = home.join(".local/share/cuba-libre-unfolded/saves");
            if documented != saves {
                unread.push(documented);
            }
        }
        Folders {
            claude_code: &self.claude_code(),
            codex: &self.codex(),
            client: &self.client(),
            instructions: &self.instructions(),
        }
        .deny_reading(&unread)
        .write()
        .context("cannot write the player's folders")?;
        folder::install(built, &self.client()).context("cannot install the player's client")
    }
}

/// The checkout this was built from or, for a worktree inside one, the checkout that holds
/// it: saves and captures of either lie there.
pub fn checkout() -> PathBuf {
    checkout_from(Path::new(env!("CARGO_MANIFEST_DIR")))
}

/// Resolve the checkout to deny for a build at `built`: the nearest ancestor marked by a
/// `.git` directory or file, widened to its owning checkout when a linked worktree is
/// nested inside it.
pub fn checkout_from(built: &Path) -> PathBuf {
    let checkout = built
        .ancestors()
        .find(|directory| {
            let marker = directory.join(".git");
            marker.is_dir() || marker.is_file()
        })
        .unwrap_or(built)
        .to_owned();
    enclosing_worktree_checkout(&checkout).unwrap_or(checkout)
}

/// When `worktree` has a `.git` file whose `gitdir` and `commondir` lead to an enclosing
/// checkout's `.git` directory, return that enclosing checkout so its saves and captures
/// remain denied as well.
fn enclosing_worktree_checkout(worktree: &Path) -> Option<PathBuf> {
    let marker = fs::read_to_string(worktree.join(".git")).ok()?;
    let git_dir_spec = marker.trim_end().strip_prefix("gitdir: ")?;
    if git_dir_spec.is_empty() {
        return None;
    }
    let git_dir = worktree.join(git_dir_spec);
    let common = fs::read_to_string(git_dir.join("commondir")).ok()?;
    let common_spec = common.trim_end();
    if common_spec.is_empty() {
        return None;
    }
    let common_dir = git_dir.join(common_spec).canonicalize().ok()?;
    let checkout = common_dir.parent()?;
    (common_dir.is_dir()
        && common_dir.file_name() == Some(OsStr::new(".git"))
        && worktree.canonicalize().ok()?.starts_with(checkout))
    .then(|| checkout.to_owned())
}
