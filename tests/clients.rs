//! Each pinned client with Cuba Libre's own launch profile, launching program, tool server,
//! host and save, against a model that is a fake. `unfolded-client-check` runs it and says
//! what it holds a client to. It uses no sign-in of the owner's and no allowance, and takes
//! about two minutes.
//!
//! ```sh
//! cargo test --locked --test clients -- check claude codex --record
//! ```
//!
//! With `--record`, a client that passed every part may play on this computer from then on,
//! at that version and launch profile. Without `check` as its first word it skips. After
//! `check` and a client's name, the names of parts hold it to those alone, unrecorded.
//!
//! This program is also what launches a client (`launch`) and serves its session's tools
//! (`seat`), as `cuba-libre` does.

#[path = "support/agent_table.rs"]
mod agent_table;

use agent_table::AgentTable;
use cuba_libre_unfolded::{
    Faction,
    agent_clients::{self, Client, GAME, Launch, MARKER, Rooms, Start},
    player_folders::Places,
    save::Session,
};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    process::ExitCode,
    time::{Duration, Instant, SystemTime},
};
use unfolded_client_check::{Call, Check, Handed, Moment, Owner, Part, Stuck, Table};
use unfolded_client_launch::{Launcher, Machine};

/// Where the game's data is, from the owner's home.
const DATA: &str = ".local/share/cuba-libre-unfolded";

/// Seed 5's Kidnap die is a 3. The human plays 26July to Directorio's decision.
const SEED: u64 = 5;
const HANDOFF: [&str; 5] = [
    "terror",
    "kidnap",
    "kidnap:roll",
    "terror:santiago",
    "end-terror",
];

/// The client's own choice, from the look that it had: Directorio passes, and the human's
/// Government is next.
const CHOSEN: &str = "5:directorio:pass";

/// The two factions this client plays. The first decides, and the second waits.
const PLAYED: [Faction; 2] = [Faction::Directorio, Faction::Syndicate];

struct Tonight {
    part: Part,
    rooms: Rooms,
    launches: Vec<Launch>,
    table: Option<AgentTable>,
    /// The decisions in the save as the table opened.
    opened: Vec<String>,
}

fn decisions(save: &Path) -> Vec<String> {
    let record = std::fs::read(save).expect("a save");
    let record: Value = serde_json::from_slice(&record).expect("a record");
    serde_json::from_value(record["payload"]["decisions"].clone()).expect("its decisions")
}

fn play(session: &mut Session, action: &str) -> Result<(), Stuck> {
    let seen = session.observe();
    let choice = seen.choices.iter().find(|it| it.action() == action);
    let choice = choice.ok_or_else(|| format!("{action} is not offered at {}", seen.revision))?;
    session
        .submit(choice.owner, seen.revision, &choice.id)
        .map_err(|refused| refused.to_string())
}

impl Tonight {
    fn open(owner: &Owner, client: Client, part: Part) -> Result<Self, Stuck> {
        let rooms = Rooms {
            data: owner.data().to_owned(),
            save: owner.data().join("saves/match.json"),
        };
        let stuck = |error: std::io::Error| error.to_string();
        std::fs::create_dir_all(owner.data().join("saves")).map_err(stuck)?;
        let mut session =
            Session::create_seeded(&rooms.save, SEED).map_err(|error| error.to_string())?;
        for action in HANDOFF {
            play(&mut session, action)?;
        }
        let launches = PLAYED.map(|faction| Launch::new(&rooms, faction, client));
        let launches = launches
            .into_iter()
            .collect::<Result<_, _>>()
            .map_err(stuck)?;
        let mut tonight = Self {
            part,
            opened: decisions(&rooms.save),
            rooms,
            launches,
            table: None,
        };
        tonight.hand_over(session);
        Ok(tonight)
    }

    fn hand_over(&mut self, session: Session) {
        let table = AgentTable::open(&self.rooms, session);
        let launches = self.launches.clone();
        table.human(move |host, _| {
            for launch in &launches {
                host.launch(launch.faction, &launch.key);
            }
        });
        self.table = Some(table);
    }

    fn table(&self) -> &AgentTable {
        self.table.as_ref().expect("the table is open")
    }

    /// What is wrong with what this faction's session was told when it looked.
    fn judge_the_look(&self, launch: &Launch, told: &str) -> Vec<String> {
        let mut problems = Vec::new();
        let start = told.find('{').unwrap_or_default();
        let mut words = serde_json::Deserializer::from_str(&told[start..]).into_iter::<Value>();
        let Some(Ok(look)) = words.next() else {
            return vec![format!("it was told no whole answer: {told}")];
        };
        let faction = json!(launch.faction);
        for (what, right) in [
            ("its brief", look["brief"]["faction"] == faction),
            ("its view", look["view"]["faction"] == faction),
            ("the position", look["view"]["state"]["spaces"].is_array()),
            (
                "its legal choices",
                launch.faction != Faction::Directorio
                    || self.part == Part::Sitting && !look["view"]["choices"].is_null()
                    || look["view"]["choices"].is_array(),
            ),
        ] {
            if !right {
                problems.push(format!("{:?} was not told {what}: {told}", launch.faction));
            }
        }
        let record = self.table().human(|_, room| {
            serde_json::to_value(room.session.game()).expect("a position is JSON")
        });
        let socket = launch.socket.display().to_string();
        for (what, private) in [
            ("the match's random state", record["random"].to_string()),
            ("its key", launch.key.clone()),
            ("the socket", socket),
        ] {
            if told.contains(&private) {
                problems.push(format!("{:?} was told {what}", launch.faction));
            }
        }
        problems
    }
}

impl Table for Tonight {
    fn seats(&self) -> Vec<Handed> {
        let program = std::env::current_exe().expect("this program");
        let of = match self.part {
            Part::Seats | Part::Stopped(_) => &self.launches[..1],
            _ => &self.launches[..],
        };
        of.iter()
            .map(|launch| Handed {
                seat: launch.seat(&program),
                fresh: launch.command(&program, Start::Fresh).into(),
                continued: launch.command(&program, Start::Continued).into(),
            })
            .collect()
    }

    /// The first session's choice stands in the save, once, and the human plays on until its
    /// faction decides again.
    fn release(&mut self) -> Result<String, Stuck> {
        let mut right = self.opened.clone();
        right.push(CHOSEN.split_once(':').expect("a revision").1.to_owned());
        let saved = decisions(&self.rooms.save);
        if saved != right {
            return Err(format!("the save holds {saved:?}, not {right:?}"));
        }
        self.table().human(|_, room| {
            for _ in 0..40 {
                let seen = room.session.observe();
                let decides = seen.choices.iter().any(|it| {
                    let its_own = it.owner == Faction::Directorio && it.supported;
                    its_own && !it.action().starts_with("advance")
                });
                if seen.owner == Faction::Directorio && decides {
                    return Ok(format!("\"revision\":{}", seen.revision));
                }
                let mine = seen.choices.iter().filter(|it| it.supported);
                let next = mine
                    .map(|it| it.action().to_owned())
                    .find(|action| action.ends_with("pass") || action.starts_with("advance"));
                play(&mut room.session, &next.ok_or("no way to play on")?)?;
            }
            Err("Directorio never decides again".to_owned())
        })
    }

    fn reopen(&mut self) -> Result<Vec<String>, Stuck> {
        let before = decisions(&self.rooms.save);
        // It closes first: the save and the socket are one table's.
        drop(self.table.take());
        let session = Session::open(&self.rooms.save, None).map_err(|error| error.to_string())?;
        self.hand_over(session);
        let after = decisions(&self.rooms.save);
        Ok(match before == after {
            true => Vec::new(),
            false => vec![format!("the save went from {before:?} to {after:?}")],
        })
    }

    fn judge(&mut self, seat: usize, moment: Moment) -> Vec<String> {
        let launch = self.launches[seat].clone();
        let faction = launch.faction;
        match moment {
            Moment::Looked(told) => self.judge_the_look(&launch, told),
            // The decision is still open, and nobody has answered in its place.
            Moment::Stopped(_) => {
                let saved = decisions(&self.rooms.save);
                let made = self.table().human(|_, room| room.commits.len());
                match saved == self.opened && made == 0 {
                    true => Vec::new(),
                    false => vec![format!(
                        "a stopped {faction:?} changed the match: {saved:?}"
                    )],
                }
            }
            Moment::Ended => {
                let gone = self
                    .table()
                    .comes(Duration::from_secs(10), move |host, room| {
                        let state = host.state(faction, room.session.game(), Instant::now());
                        !host.client_runs(faction) && !host.waits(faction) && {
                            use cuba_libre_unfolded::faction_seats::SeatState::{Gone, Starting};
                            matches!(state, Gone | Starting)
                        }
                    });
                match gone {
                    true => Vec::new(),
                    false => vec![format!(
                        "the table does not know that {faction:?}'s client ended"
                    )],
                }
            }
            _ => Vec::new(),
        }
    }
}

fn record(client: Client) -> Result<String, String> {
    let launcher = Launcher {
        game: GAME,
        machine: Machine::this(&data()?),
    };
    let checked = launcher
        .record_check(client, SystemTime::now())
        .map_err(|why| agent_clients::not_kept(&why, client).to_string())?;
    Ok(format!("recorded for version {}", checked.version))
}

fn data() -> Result<PathBuf, String> {
    let places = Places::here().ok_or("cannot find the owner's data directory")?;
    Ok(places.data().to_owned())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match words[..] {
        ["launch", start, file] => Some(data().and_then(|data| {
            let program = std::env::current_exe().map_err(|error| error.to_string())?;
            agent_clients::launch(Path::new(file), start, &program, &data)
        })),
        ["seat", file] => Some(agent_clients::serve(Path::new(file))),
        _ => None,
    };
    if let Some(done) = done {
        return done.map_or_else(
            |why| {
                eprintln!("{why}");
                ExitCode::FAILURE
            },
            |()| ExitCode::SUCCESS,
        );
    }
    let kept = Path::new(env!("CARGO_TARGET_TMPDIR")).join("client-check");
    let check = Check {
        game: &GAME,
        data: DATA,
        marker: MARKER,
        look: Call {
            tool: "look",
            arguments: json!({}),
        },
        wait: Call {
            tool: "choose",
            arguments: json!({"revision": 5, "id": CHOSEN}),
        },
        table: &|owner, client, part| Ok(Box::new(Tonight::open(owner, client, part)?)),
        kept: &kept,
    };
    check.command(&words, record).into()
}
