use cuba_libre_unfolded::agent_clients::{self, Client, Step};
use cuba_libre_unfolded::tabletop::{self, Options};
use std::path::{Path, PathBuf};

/// What the game runs itself again for, and what the owner does once for each client,
/// through `scripts/play`. Nothing of the window starts for these.
fn agents(words: &[String]) -> Option<Result<(), String>> {
    let data = || {
        let places = cuba_libre_unfolded::player_folders::Places::here();
        let places = places.ok_or("this computer names no home directory for the game's data")?;
        Ok::<_, String>(places.data().to_owned())
    };
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    Some(match words[..] {
        // In the window of an agent's client.
        ["launch", start, file] => data().and_then(|data| {
            let program = std::env::current_exe().map_err(|error| error.to_string())?;
            agent_clients::launch(Path::new(file), start, &program, &data)
        }),
        // As the client starts its tools.
        ["seat", file] => agent_clients::serve(Path::new(file)),
        [step, client] => {
            let step = Step::named(step)?;
            let client = Client::named(client).ok_or("name claude or codex".to_owned());
            client.and_then(|client| {
                let done = step.take(client, &data()?).map_err(|why| why.to_string())?;
                println!("{done}");
                Ok(())
            })
        }
        _ => return None,
    })
}

fn run() -> Result<(), String> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    if let Some(done) = agents(&words) {
        return done;
    }
    let mut args = words.into_iter();
    let mut sized_seat = false;
    let mut options = Options {
        art: PathBuf::from("art/atlas"),
        cards: PathBuf::new(),
        save: PathBuf::new(),
        recover: None,
        socket: None,
        players: None,
        agent: false,
        #[cfg(feature = "occupancy-review")]
        occupancy_review: None,
        seat_size: bevy::prelude::UVec2::new(1920, 1280),
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            #[cfg(feature = "occupancy-review")]
            "--occupancy-review" => {
                let case = args.next().ok_or("--occupancy-review needs CASE:SPACE")?;
                options.occupancy_review = Some(tabletop::OccupancyReview::named(&case)?);
            }
            "--art" => options.art = args.next().ok_or("--art needs a directory")?.into(),
            "--cards" => options.cards = args.next().ok_or("--cards needs a directory")?.into(),
            "--save" => options.save = args.next().ok_or("--save needs a file")?.into(),
            "--recover-from" => {
                options.recover = Some(
                    args.next()
                        .ok_or("--recover-from needs the original save path")?
                        .into(),
                )
            }
            "--socket" => options.socket = Some(args.next().ok_or("--socket needs a path")?.into()),
            "--player-socket" => {
                options.players = Some(args.next().ok_or("--player-socket needs a path")?.into());
            }
            "--agent-seat" => options.agent = true,
            "--seat-size" => {
                sized_seat = true;
                let size = args.next().ok_or("--seat-size needs WIDTHxHEIGHT")?;
                let (width, height) = size
                    .split_once('x')
                    .ok_or("--seat-size needs WIDTHxHEIGHT")?;
                let width: u32 = width.parse().map_err(|_| "Invalid seat width")?;
                let height: u32 = height.parse().map_err(|_| "Invalid seat height")?;
                if !(640..=4096).contains(&width) || !(480..=2160).contains(&height) {
                    return Err("Seat size must be within 640x480 through 4096x2160".into());
                }
                options.seat_size = bevy::prelude::UVec2::new(width, height);
            }
            "--help" => {
                println!(
                    "cuba-libre --cards DIRECTORY --save FILE [--art art/atlas] [--recover-from ORIGINAL] [--player-socket SOCKET] [--agent-seat [--socket SOCKET] [--seat-size WIDTHxHEIGHT]]\nPrepared Terror task candidate. Recovery reads ORIGINAL.previous into an unused FILE. Development sessions idle out after 30 minutes. --player-socket is where agent sessions play the factions handed over."
                );
                #[cfg(feature = "occupancy-review")]
                println!(
                    "--occupancy-review CASE:SPACE opens a read-only native comparison. Supply --cards and omit --save, --recover-from and --player-socket."
                );
                return Ok(());
            }
            _ => return Err(format!("Unknown argument: {arg}")),
        }
    }
    #[cfg(feature = "occupancy-review")]
    let reading_occupancy = options.occupancy_review.is_some();
    #[cfg(not(feature = "occupancy-review"))]
    let reading_occupancy = false;
    if reading_occupancy
        && (!options.save.as_os_str().is_empty()
            || options.recover.is_some()
            || options.players.is_some())
    {
        return Err("Occupancy review has no save, recovery or faction player socket.".into());
    }
    if options.cards.as_os_str().is_empty()
        || (!reading_occupancy && options.save.as_os_str().is_empty())
    {
        return Err("Both --cards DIRECTORY and --save FILE are required; use --help.".into());
    }
    if options.socket.is_some() && !options.agent {
        return Err("--socket requires --agent-seat".into());
    }
    if sized_seat && !options.agent {
        return Err("--seat-size requires --agent-seat".into());
    }
    tabletop::run(options)
}
fn main() {
    if let Err(error) = run() {
        eprintln!("cuba-libre: {error}");
        std::process::exit(1);
    }
}
