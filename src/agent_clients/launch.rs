//! One hand-over of a faction to an agent that the table starts: what its session is
//! started with, and the two programs that read that. It stands in a file that only the
//! owner can read, beside the folder that the session runs in. The session itself has no
//! tool that reads a file.

use super::official::launcher;
use super::profile::{GAME, MARKER, instructions};
use super::tools;
use super::why::{self, Refused};
use crate::Faction;
use crate::player_folders::Places;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use unfolded_client_launch::{Client, Seat, Start};
use unfolded_client_terminals::Terminals;
use unfolded_tool_server::{Offer, Record, Served, Server, Unserved};

/// Where the sessions of one save's table are, and where that table listens for them.
#[derive(Clone, Debug)]
pub struct Rooms {
    /// The game's data directory.
    pub data: PathBuf,
    /// The save, whose table's terminals hold the clients' windows.
    pub save: PathBuf,
}

impl Rooms {
    /// Where the table listens for the agents it starts. A save has one such place, so a
    /// table that can claim it knows that no other table of that save runs agents.
    pub fn socket(&self) -> PathBuf {
        self.sessions().join("table.sock")
    }

    /// The folder of the save's sessions, named as its terminals tell saves apart, and
    /// short: a socket's path holds 107 bytes at most.
    fn sessions(&self) -> PathBuf {
        let terminals = Terminals::of(&self.save);
        let named = terminals.server().rsplit('-').next().unwrap_or_default();
        self.data.join("sessions").join(named)
    }

    /// Make the folder that everything is in, for the owner alone.
    pub fn make(&self) -> io::Result<()> {
        let mut folders = fs::DirBuilder::new();
        folders.recursive(true).mode(0o700);
        folders.create(self.sessions())
    }
}

/// What one session is started with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Launch {
    /// The name of its window, such as `directorio-1`.
    pub window: String,
    /// The faction it plays.
    pub faction: Faction,
    pub client: Client,
    /// What names the Codex home of this faction of this save.
    home: String,
    /// The folder that the session runs in, and no other.
    pub folder: PathBuf,
    /// Where its table listens.
    pub socket: PathBuf,
    /// The save, whose table's terminals hold the window.
    pub terminals: PathBuf,
    /// What lets this session take its seat, and none before or after it.
    pub key: String,
}

impl Launch {
    /// A new launch, with a folder that no other had, written into its file.
    pub fn new(rooms: &Rooms, faction: Faction, client: Client) -> io::Result<Self> {
        rooms.make()?;
        let key = key()?;
        for number in 1.. {
            let launch = Self::numbered(rooms, faction, client, &key, number);
            match keep(&launch.file(), &launch) {
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                written => return written.map(|()| launch),
            }
        }
        unreachable!("a number is free")
    }

    fn numbered(rooms: &Rooms, faction: Faction, client: Client, key: &str, number: u32) -> Self {
        let sessions = rooms.sessions();
        let window = format!("{}-{number}", faction.slug());
        let table = sessions.file_name().unwrap_or_default().to_string_lossy();
        Self {
            faction,
            client,
            home: format!("{table}.{}", faction.slug()),
            folder: sessions.join(&window),
            socket: rooms.socket(),
            terminals: rooms.save.clone(),
            key: key.to_owned(),
            window,
        }
    }

    /// The launch that stands for every other, with nothing in it of this machine.
    pub(super) fn example(data: &Path) -> Self {
        let rooms = Rooms {
            data: data.to_owned(),
            save: PathBuf::from("/example.json"),
        };
        Self::numbered(&rooms, Faction::Directorio, Client::Codex, "", 1)
    }

    /// The file it stands in.
    pub fn file(&self) -> PathBuf {
        self.folder.with_extension("seat")
    }

    fn read(file: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(file)
            .map_err(|error| format!("cannot read {}: {error}", file.display()))?;
        serde_json::from_str(&text)
            .map_err(|error| format!("{} is no seat of the table's: {error}", file.display()))
    }

    /// Say beside the launch why its client does not run: nobody reads that in its window,
    /// which closes at once.
    fn give_reason(&self, why: Refused) -> String {
        // Without it the table says only that the client ended.
        let _: io::Result<()> = keep(&self.folder.with_extension("refused"), &why);
        why.to_string()
    }

    /// Why its program did not run its client, if it said so.
    pub(super) fn reason(&self) -> Option<Refused> {
        let text = fs::read_to_string(self.folder.with_extension("refused")).ok()?;
        serde_json::from_str(&text).ok()
    }

    /// The seat as the shared launcher takes it. `program` serves the session's tools.
    pub fn seat(&self, program: &Path) -> Seat {
        Seat {
            name: self.window.clone(),
            key: self.home.clone(),
            folder: self.folder.clone(),
            instructions: instructions(self.faction),
            command: program.to_owned(),
            args: vec![
                "seat".to_owned(),
                self.file().to_string_lossy().into_owned(),
            ],
            tools: tools::NAMES.map(str::to_owned).into(),
        }
    }

    /// The command that runs this session's client in a terminal, by [`launch`].
    pub fn command(&self, program: &Path, start: Start) -> [OsString; 4] {
        [
            program.as_os_str().to_owned(),
            "launch".into(),
            named(start).into(),
            self.file().into_os_string(),
        ]
    }

    /// Whether the table says that it still wants this client.
    fn wanted(&self) -> bool {
        let asked = || {
            let mut table = UnixStream::connect(&self.socket)?;
            writeln!(table, "{}", json!({"op": "wanted", "key": self.key}))?;
            let mut answer = String::new();
            BufReader::new(table).read_line(&mut answer)?;
            serde_json::from_str::<Value>(&answer).map_err(io::Error::from)
        };
        asked().is_ok_and(|answer| answer["status"] == "wanted")
    }

    /// Open the request that the table keeps for as long as this session's client may run.
    fn runs(&self) -> io::Result<UnixStream> {
        let mut table = UnixStream::connect(&self.socket)?;
        writeln!(table, "{}", json!({"op": "runs", "key": self.key}))?;
        Ok(table)
    }
}

fn named(start: Start) -> &'static str {
    match start {
        Start::Fresh => "fresh",
        Start::Continued => "continued",
    }
}

/// A secret that nobody can guess.
fn key() -> io::Result<String> {
    let mut random = [0; 16];
    fs::File::open("/dev/urandom")?.read_exact(&mut random)?;
    Ok(random.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// Do what this program runs itself again for, if `words` ask that. Nothing of the window
/// starts for it. The program of the client check runs itself with the same words.
pub fn run_again(words: &[String]) -> Option<Result<(), String>> {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    Some(match words[..] {
        // In the window of an agent's client.
        ["launch", start, file] => data().and_then(|data| {
            let program = std::env::current_exe().map_err(|error| error.to_string())?;
            launch(Path::new(file), start, &program, &data)
        }),
        // As the client starts its tools.
        ["seat", file] => serve(Path::new(file)),
        _ => return None,
    })
}

/// The game's data directory on this computer.
pub(super) fn data() -> Result<PathBuf, String> {
    let places = Places::here();
    let places = places.ok_or("this computer names no home directory for the game's data")?;
    Ok(places.data().to_owned())
}

/// Keep `value` in a new file that only the owner can read.
fn keep(file: &Path, value: &impl Serialize) -> io::Result<()> {
    let mut open = fs::File::options();
    open.write(true).create_new(true).mode(0o600);
    open.open(file)?
        .write_all(serde_json::to_string(value)?.as_bytes())
}

/// Run the client of the launch in `file`, in this terminal, until it ends or the table
/// closes it. `start` is `fresh` or `continued`, `program` is this program, and `data` is
/// the game's data directory.
///
/// The table is asked first, and what it answers, or its end, closes the client at any time
/// from then on. So a client is started for no table that is gone or has taken the faction
/// back, and none outlives its table.
fn launch(file: &Path, start: &str, program: &Path, data: &Path) -> Result<(), String> {
    let start = [Start::Fresh, Start::Continued]
        .into_iter()
        .find(|it| named(*it) == start)
        .ok_or_else(|| format!("{start} is no way to start a session"))?;
    let launch = Launch::read(file)?;
    let table = launch
        .runs()
        .map_err(|error| format!("The table is gone: {error}"))?;
    std::thread::spawn({
        let window = launch.window.clone();
        let terminals = Terminals::of(&launch.terminals);
        move || {
            let _ = BufReader::new(table).read_line(&mut String::new());
            terminals.close(&[window]);
        }
    });
    let session = launcher(data)
        .start(launch.client, &launch.seat(program), start)
        .map_err(|found| launch.give_reason(why::not_ready(&found)))?;
    if !launch.wanted() {
        return Err("The table wants no agent here any more.".to_owned());
    }
    if let Some(line) = &session.typed {
        println!("{MARKER}{line}");
    }
    let ran = session.run().map(drop);
    ran.map_err(|error| launch.give_reason(why::not_run(launch.client, &error)))
}

/// Serve the tools of the launch in `file` on standard input and output until its client
/// ends, to the session that was admitted once its client had passed every check.
fn serve(file: &Path) -> Result<(), String> {
    let launch = Launch::read(file)?;
    launch.server().run().map_err(|error| match error {
        Unserved::NotAdmitted => "This is for the clients that the game starts itself.".to_owned(),
        error => error.to_string(),
    })
}

impl Launch {
    /// The tool server of this launch's session.
    pub fn server(&self) -> Server<tools::Seat> {
        Server {
            offer: Offer {
                name: GAME.server.to_owned(),
                version: env!("CARGO_PKG_VERSION").to_owned(),
                instructions: "The table of your match of Cuba Libre.".to_owned(),
                tools: tools::offered(),
            },
            protocol: tools::Seat::new(&self.key),
            socket: self.socket.clone(),
            record: Record::of(&self.folder),
            served: Served::launched(self.client, GAME.admission),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    /// Nobody reads the window that a client was to run in, so what its program refuses for
    /// comes back to the table with its remedy.
    #[test]
    fn a_refusal_in_the_window_comes_back_with_its_remedy() {
        let dir = tempfile::tempdir().unwrap();
        let rooms = Rooms {
            data: dir.path().to_owned(),
            save: dir.path().join("match.json"),
        };
        let launch = Launch::new(&rooms, Faction::Directorio, Client::Codex).unwrap();
        let _table = UnixListener::bind(rooms.socket()).unwrap();
        assert_eq!(launch.reason(), None);
        // Nothing here is prepared for an agent.
        let program = Path::new("/bin/false");
        let refused = super::launch(&launch.file(), "fresh", program, dir.path()).unwrap_err();
        let told = launch.reason().unwrap();
        assert_eq!(told.to_string(), refused);
        assert!(!told.client_runs && !told.remedy.is_empty(), "{told}");
    }
}
