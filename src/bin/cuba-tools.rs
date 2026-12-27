use anyhow::{Context, Result, anyhow, bail};
use cuba_libre_unfolded::{
    Start,
    assets::prepare_play_cards,
    layout_record,
    player_folders::{CLIENT, Places},
    save::Session,
    seat_brief::BriefWriter,
    seat_wait,
};
use std::{
    io::{BufRead, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use unfolded_record_replacement::previous_path;
use unfolded_seat_client::{
    self as seat_client, Connection, Outcome,
    hosting::{self, Kept, Next},
};

const USAGE: &str = "Usage: cuba-tools seat [--brief] SOCKET [JSON_REQUEST ...]
       cuba-tools seat-wait SOCKET [--timeout SECONDS]
       cuba-tools player-folders
       cuba-tools prepare-play DATA_DIRECTORY [CARD_SOURCE]
       cuba-tools play-save SAVE_DIRECTORY [EXPLICIT_SAVE]
       cuba-tools replay-save OUTPUT [[--standard] [--seed N] | --start FILE] [--stdin | - | DECISION ...]
       cuba-tools layout-record check|derive [--record RECORD] [--source FIGCRAFT]

seat: Without requests, reads JSON lines from stdin. Exits nonzero for refused/missed/skipped/malformed or missing replies.
--brief prints each reply as one short JSON line: its status, revision, settled and error, and each rules choice's id, label and supported, with the explanation of an unsupported one.

seat-wait: keeps a held seat's windowless table running, so that agent sessions can play its handed-over factions, and answers nothing itself. Prints a line whenever the revision, the faction the table waits for or what holds an agent's choice changes, and returns when the table needs this seat: no agent's faction is awaited, or something opened here holds an agent's choice. Exits 0 then, 3 when the time (240 s unless given) is up, 4 when no seat listens there, 1 otherwise.

player-folders: writes the folders an agent player's sessions run in, one for Claude Code and one for Codex, and installs their client, the cuba-player beside this program. Refuses, and names, any file it did not write.

prepare-play: checks the installed private cards and installs missing verified copies from the configured source. Supplying CARD_SOURCE records that directory after successful preparation.

play-save: prints the default save path this build can use. With EXPLICIT_SAVE, checks that path and prints nothing on success. Creates no files.

replay-save: creates a new save at OUTPUT and replays each DECISION (bare action without revision prefix) through the rules authority. The match starts at the prepared card 17 position, which the tests use, with --seed N, or OS entropy if omitted; with --standard it starts as the app's new game does, from the printed standard set-up with a deck that the seed shuffles, without cards 20 and 21 and the Propaganda cards, which that deck does not hold yet; with --start FILE it starts at the position, deck and random state that FILE describes, a JSON object like the payload.start of any save. A start that the rules do not allow is refused with what is wrong in it. With no DECISION arguments, writes the opening save at revision 0 without reading stdin; pass --stdin (or -) to read one action per line from stdin (ignoring blank lines and # comments). Refuses to overwrite an existing file or .previous history, removes partial files on a refused decision, removes the intermediate .previous on success, and prints a one-line JSON summary.

layout-record: derives the execution record's ended and passed rectangles from FigCraft's absoluteBounds in the saved design, through the installed figcraft-cli at or above the minimum version in src/layout_record.rs (art/atlas/EXECUTION.md, Layout record). check compares them with the committed record; derive prints them as record sections. Reads both files and writes neither. RECORD defaults to art/atlas/atlas-execution.layout.json and FIGCRAFT to the record's source beside it. Run from the checkout root. Exits 0 when every rectangle matches, 1 otherwise, naming each stale rectangle or missing node.";

/// How long past its time a seat that stopped answering is waited for.
const GRACE: Duration = Duration::from_secs(10);

fn seat(mut args: Vec<String>) -> Result<u8> {
    let brief = args.first().is_some_and(|flag| flag == "--brief");
    if brief {
        args.remove(0);
    }
    let [socket, given @ ..] = &args[..] else {
        bail!("{USAGE}");
    };
    let requests = seat_client::requests(given, &mut std::io::stdin().lock())?;
    let connection = Connection::open(Path::new(socket))?;
    let deadline = Instant::now() + Duration::from_secs(180);
    let stdout = std::io::stdout().lock();
    let mut output: Box<dyn Write> = if brief {
        Box::new(BriefWriter::new(stdout))
    } else {
        Box::new(stdout)
    };
    let outcome = connection.send(&requests, &mut output, || {
        if Instant::now() >= deadline {
            bail!("Seat response deadline exceeded");
        }
        Ok(())
    })?;
    output.flush()?;
    if let Outcome::Short { answered } = outcome {
        eprintln!("Seat answered {answered}/{} requests", requests.len());
    }
    Ok(u8::from(outcome != Outcome::Answered))
}

fn wait(args: &[String]) -> Result<u8> {
    let (socket, seconds) = match args {
        [socket] => (socket, 240),
        [socket, flag, seconds] if flag == "--timeout" => {
            (socket, seconds.parse().context("--timeout needs seconds")?)
        }
        _ => bail!("{USAGE}"),
    };
    let until = Instant::now()
        .checked_add(Duration::from_secs(seconds))
        .context("--timeout is too long")?;
    let mut shown = None;
    let kept = hosting::keep_running(
        Path::new(socket),
        until,
        || match Instant::now() >= until + GRACE {
            true => bail!("The seat did not answer in time."),
            false => Ok(()),
        },
        |pause| {
            std::thread::sleep(pause);
            Ok(())
        },
        |answer| {
            let seen = seat_wait::Seen::of(answer)
                .ok_or_else(|| anyhow!("The seat's answer describes no faction seats: {answer}"))?;
            if answer["table"]["settled"] != true {
                return Ok(Next::Go);
            }
            if shown.as_ref() != Some(&seen) {
                println!("{}", serde_json::to_string(&seen)?);
                std::io::stdout().flush()?;
            }
            let needed = seen.needs_the_seat();
            shown = Some(seen);
            Ok(if needed { Next::Stop(()) } else { Next::Rest })
        },
    )
    .map_err(|failed| anyhow!("{failed}"))?;
    Ok(match kept {
        Kept::Stopped(()) => 0,
        Kept::TimedOut => 3,
        Kept::Gone(gone) => {
            eprintln!("cuba-tools: {gone}");
            4
        }
    })
}

fn player_folders() -> Result<u8> {
    let places = Places::here().context("Cannot find the data directory: set HOME.")?;
    let built = std::env::current_exe()?.with_file_name(CLIENT);
    if !built.is_file() {
        bail!(
            "{} is missing. Build it: cargo build --locked --bin {CLIENT}",
            built.display()
        );
    }
    places.write(&built)?;
    println!(
        "Claude Code's folder: {}\nCodex's folder: {}\nClient: {}\n\nIn a new terminal for each seat, run either command:\n  cd -- '{}' && claude\n  cd -- '{}' && codex\nThen paste that faction's copied game line at the player prompt.",
        places.claude_code().display(),
        places.codex().display(),
        places.client().display(),
        places.claude_code().display(),
        places.codex().display()
    );
    Ok(0)
}

fn layout_record(args: &[String]) -> Result<u8> {
    let [mode, options @ ..] = args else {
        bail!("{USAGE}");
    };
    let pilot = &layout_record::EXECUTION;
    let mut record = PathBuf::from(pilot.record);
    let mut source = None;
    let mut options = options.iter();
    while let Some(option) = options.next() {
        let value = options.next().ok_or_else(|| anyhow!("{USAGE}"))?;
        match option.as_str() {
            "--record" => record = value.into(),
            "--source" => source = Some(PathBuf::from(value)),
            _ => bail!("{USAGE}"),
        }
    }
    let text = std::fs::read_to_string(&record)
        .with_context(|| format!("cannot read the record {}", record.display()))?;
    let json: serde_json::Value =
        serde_json::from_str(&text).with_context(|| format!("{} is not JSON", record.display()))?;
    let source = match source {
        Some(source) => source,
        None => {
            let name = json["source"]
                .as_str()
                .with_context(|| format!("{} names no source", record.display()))?;
            record.with_file_name(name)
        }
    };
    let mut figcraft = layout_record::Cli::new(&source)?;
    let sections = pilot
        .sections
        .iter()
        .map(|s| s.0)
        .collect::<Vec<_>>()
        .join(", ");
    match mode.as_str() {
        "derive" => {
            let derivation = layout_record::derive(pilot, &json, &mut figcraft)?;
            println!("{:#}", derivation.sections());
            let mut problems = derivation.problems;
            problems.extend(derivation.parts.iter().filter_map(|part| part.unfound()));
            for problem in &problems {
                eprintln!("{problem}");
            }
            Ok(u8::from(!problems.is_empty()))
        }
        "check" => {
            let report = layout_record::check(pilot, &json, &mut figcraft)?;
            for problem in &report.problems {
                println!("{problem}");
            }
            if report.problems.is_empty() {
                println!(
                    "{} rectangles in {sections} of {} match {} ({})",
                    report.rectangles,
                    record.display(),
                    source.display(),
                    figcraft.version()
                );
                Ok(0)
            } else {
                let others = report.problems.len() - report.mismatched;
                println!(
                    "{} of {} rectangles in {sections} of {} do not match {} ({}){}",
                    report.mismatched,
                    report.rectangles,
                    record.display(),
                    source.display(),
                    figcraft.version(),
                    if others == 0 {
                        String::new()
                    } else {
                        format!("; {others} other problem(s) above")
                    }
                );
                Ok(1)
            }
        }
        _ => bail!("{USAGE}"),
    }
}

#[derive(Debug, PartialEq, Eq)]
enum DecisionSource<'a> {
    Positional(&'a [String]),
    Stdin,
}

/// Where a written save's match starts.
#[derive(Debug, PartialEq, Eq)]
enum StartSource<'a> {
    /// The prepared card 17 position, or with `standard` the printed set-up and a shuffled deck,
    /// from this seed or from OS entropy.
    Opening { standard: bool, seed: Option<u64> },
    /// The start this file describes, as a save records it.
    File(&'a Path),
}

#[derive(Debug, PartialEq, Eq)]
struct ReplaySaveArgs<'a> {
    output: &'a Path,
    start: StartSource<'a>,
    decisions: DecisionSource<'a>,
}

fn read_decisions<R: BufRead>(source: DecisionSource<'_>, reader: R) -> Result<Vec<String>> {
    match source {
        DecisionSource::Positional(given) => Ok(given.to_vec()),
        DecisionSource::Stdin => {
            let mut decisions = Vec::new();
            for line in reader.lines() {
                let line = line.context("reading decisions from stdin")?;
                let trimmed = line.trim();
                if trimmed.is_empty() || trimmed.starts_with('#') {
                    continue;
                }
                decisions.push(trimmed.to_owned());
            }
            Ok(decisions)
        }
    }
}

fn replay_save_with<R: BufRead>(args: ReplaySaveArgs<'_>, reader: R) -> Result<serde_json::Value> {
    let (seed, start) = match args.start {
        StartSource::Opening { standard, seed } => {
            let seed = seed.map_or_else(unfolded_random::fresh_seed, Ok)?;
            let opening = if standard {
                Start::standard
            } else {
                Start::prepared
            };
            (seed, opening(seed))
        }
        StartSource::File(path) => {
            let bytes = std::fs::read(path)
                .with_context(|| format!("reading the start {}", path.display()))?;
            let start: Start = serde_json::from_slice(&bytes)
                .with_context(|| format!("{} does not describe a start", path.display()))?;
            (start.random, start)
        }
    };
    let output = args.output;
    let mut session = Session::create_from(output, start)?;
    let decisions = match read_decisions(args.decisions, reader) {
        Ok(decisions) => decisions,
        Err(error) => {
            drop(session);
            let _ = std::fs::remove_file(output);
            return Err(error);
        }
    };
    for (index, action) in decisions.iter().enumerate() {
        let view = session.observe();
        let id = format!("{}:{action}", view.revision);
        let owner = view
            .choices
            .iter()
            .find(|choice| choice.id == id)
            .map_or(view.owner, |choice| choice.owner);
        if let Err(error) = session.submit(owner, view.revision, &id) {
            drop(session);
            let _ = std::fs::remove_file(output);
            let _ = std::fs::remove_file(previous_path(output));
            bail!(
                "decision {} of {} ({action:?}) at revision {}: {error}",
                index + 1,
                decisions.len(),
                view.revision
            );
        }
    }
    let view = session.observe();
    drop(session);
    if let Err(error) = std::fs::remove_file(previous_path(output))
        && error.kind() != std::io::ErrorKind::NotFound
    {
        return Err(error)
            .with_context(|| format!("removing intermediate {}", previous_path(output).display()));
    }
    Ok(serde_json::json!({
        "path": output.display().to_string(),
        "seed": seed,
        "revision": view.revision,
        "current_card": view.current_card,
        "owner": view.owner,
        "decisions": decisions.len(),
        "operation": view.operation,
    }))
}

fn parse_replay_save_args(args: &[String]) -> Result<ReplaySaveArgs<'_>> {
    let Some((output, mut rest)) = args.split_first() else {
        bail!("{USAGE}");
    };
    if output.starts_with("--") || output == "-" {
        bail!("{USAGE}");
    }
    let (mut standard, mut seed, mut file) = (false, None, None);
    let mut from_stdin = false;
    loop {
        match rest {
            [flag, tail @ ..] if flag == "--standard" && !standard => {
                standard = true;
                rest = tail;
            }
            [flag, value, tail @ ..] if flag == "--seed" && seed.is_none() => {
                seed = Some(value.parse().context("--seed needs a u64 seed")?);
                rest = tail;
            }
            [flag, value, tail @ ..] if flag == "--start" && file.is_none() => {
                file = Some(Path::new(value));
                rest = tail;
            }
            [flag, tail @ ..] if (flag == "--stdin" || flag == "-") && !from_stdin => {
                from_stdin = true;
                rest = tail;
            }
            [flag, ..] if flag.starts_with("--") || flag == "-" => bail!("{USAGE}"),
            _ => break,
        }
    }
    let start = match file {
        // A described start has its own position and random state.
        Some(_) if standard || seed.is_some() => bail!("{USAGE}"),
        Some(file) => StartSource::File(file),
        None => StartSource::Opening { standard, seed },
    };
    if rest.iter().any(|arg| arg == "--stdin" || arg == "-") {
        bail!("--stdin cannot be combined with positional DECISION arguments\n\n{USAGE}");
    }
    if rest.iter().any(|arg| arg.starts_with("--")) {
        bail!("{USAGE}");
    }
    let decisions = if from_stdin {
        if !rest.is_empty() {
            bail!("--stdin cannot be combined with positional DECISION arguments\n\n{USAGE}");
        }
        DecisionSource::Stdin
    } else {
        DecisionSource::Positional(rest)
    };
    Ok(ReplaySaveArgs {
        output: Path::new(output),
        start,
        decisions,
    })
}

fn replay_save(args: &[String]) -> Result<u8> {
    let parsed = parse_replay_save_args(args)?;
    let summary = replay_save_with(parsed, std::io::stdin().lock())?;
    println!("{}", serde_json::to_string(&summary)?);
    Ok(0)
}

fn run() -> Result<u8> {
    let mut args = std::env::args().skip(1);
    let Some(command) = args.next() else {
        bail!("{USAGE}");
    };
    let args: Vec<_> = args.collect();
    match command.as_str() {
        "seat" => seat(args),
        "seat-wait" => wait(&args),
        "player-folders" if args.is_empty() => player_folders(),
        "prepare-play" if (1..=2).contains(&args.len()) => {
            prepare_play_cards(Path::new(&args[0]), args.get(1).map(Path::new))?;
            Ok(0)
        }
        "play-save" if (1..=2).contains(&args.len()) => {
            let directory = Path::new(&args[0]);
            let explicit = args.get(1).map(Path::new);
            let path =
                cuba_libre_unfolded::save::play_save_path(directory, explicit, |path, error| {
                    eprintln!("Skipping {}. {error:#}", path.display());
                })?;
            if explicit.is_none() {
                if path != directory.join("task.json") {
                    eprintln!(
                        "Using {}. The skipped save files were preserved.",
                        path.display()
                    );
                }
                println!("{}", path.display());
            }
            Ok(0)
        }
        "replay-save" => replay_save(&args),
        "layout-record" => layout_record(&args),
        _ => bail!("{USAGE}"),
    }
}
fn main() {
    match run() {
        Ok(status) => std::process::exit(status.into()),
        Err(e) => {
            eprintln!("cuba-tools: {e:#}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// `--seed N` alone.
    fn seeded(seed: u64) -> StartSource<'static> {
        StartSource::Opening {
            standard: false,
            seed: Some(seed),
        }
    }

    /// `--standard` writes the printed set-up with the deck that its seed shuffles, and a new
    /// one each time without a seed.
    #[test]
    fn replay_save_starts_from_the_standard_set_up_with_a_shuffled_deck() {
        let dir = tempfile::tempdir().unwrap();
        let opened = |name: &str, given: &[&str]| {
            let output = dir.path().join(name);
            let args: Vec<String> = [output.to_str().unwrap(), "--standard"]
                .iter()
                .chain(given)
                .map(|arg| arg.to_string())
                .collect();
            let args = parse_replay_save_args(&args).unwrap();
            let summary = replay_save_with(args, Cursor::new(b"")).unwrap();
            let session = Session::open(&output, None).unwrap();
            (summary["seed"].as_u64().unwrap(), session.game().clone())
        };
        let (seed, game) = opened("seven.json", &["--seed", "7"]);
        assert_eq!((seed, game), (7, Start::standard(7).game().unwrap()));
        let (seed, game) = opened("fresh.json", &[]);
        assert_eq!(game, Start::standard(seed).game().unwrap());
        assert_ne!(seed, opened("other.json", &[]).0);
    }

    #[test]
    fn replay_save_creates_seeded_save_and_cleans_intermediate_previous() {
        let dir = tempfile::tempdir().unwrap();
        let output = dir.path().join("replayed.json");
        let given: Vec<String> = ["terror", "kidnap", "kidnap:roll"]
            .into_iter()
            .map(String::from)
            .collect();

        let summary = replay_save_with(
            ReplaySaveArgs {
                output: &output,
                start: seeded(Session::KIDNAP_ROLLS_1),
                decisions: DecisionSource::Positional(&given),
            },
            Cursor::new(b""),
        )
        .unwrap();

        assert_eq!(summary["seed"], Session::KIDNAP_ROLLS_1);
        assert_eq!(summary["revision"], 3);
        assert_eq!(summary["current_card"], 17);
        assert_eq!(summary["decisions"], 3);
        assert!(output.is_file());
        assert!(
            !previous_path(&output).exists(),
            "intermediate .previous should be removed on success"
        );

        let reopened = Session::open(&output, None).unwrap();
        assert_eq!(reopened.observe().revision, 3);
        cuba_libre_unfolded::save::play_save_path(dir.path(), Some(&output), |_, _| {}).unwrap();
    }

    #[test]
    fn replay_save_without_decisions_writes_opening_save_without_reading_stdin() {
        let dir = tempfile::tempdir().unwrap();
        let output = dir.path().join("opening.json");
        // Unread invalid stdin would fail if replay-save implicitly read stdin.
        let stdin = Cursor::new(b"not-a-legal-decision\n");

        let summary = replay_save_with(
            ReplaySaveArgs {
                output: &output,
                start: seeded(Session::KIDNAP_ROLLS_1),
                decisions: DecisionSource::Positional(&[]),
            },
            stdin,
        )
        .unwrap();

        assert_eq!(summary["revision"], 0);
        assert_eq!(summary["decisions"], 0);
        assert!(output.is_file());
        assert!(!previous_path(&output).exists());
    }

    #[test]
    fn replay_save_reads_decisions_from_stdin_skipping_blanks_and_comments() {
        let dir = tempfile::tempdir().unwrap();
        let output = dir.path().join("from-stdin.json");
        let stdin = Cursor::new(b"# Opening\n\n  terror  \n# Kidnap next\nkidnap\n");

        let summary = replay_save_with(
            ReplaySaveArgs {
                output: &output,
                start: seeded(Session::KIDNAP_ROLLS_1),
                decisions: DecisionSource::Stdin,
            },
            stdin,
        )
        .unwrap();

        assert_eq!(summary["revision"], 2);
        assert_eq!(summary["decisions"], 2);
        assert!(output.is_file());
        assert!(!previous_path(&output).exists());
    }

    #[test]
    fn replay_save_arg_parser_handles_stdin_flags_and_rejects_mixed_sources() {
        for flag in ["--stdin", "-"] {
            let args: Vec<String> = ["out.json", "--seed", "19", flag]
                .into_iter()
                .map(String::from)
                .collect();
            let parsed = parse_replay_save_args(&args).unwrap();
            assert_eq!(parsed.output, Path::new("out.json"));
            assert_eq!(parsed.start, seeded(19));
            assert_eq!(parsed.decisions, DecisionSource::Stdin);
        }

        for mixed in [
            vec!["out.json", "--stdin", "terror"],
            vec!["out.json", "-", "terror"],
            vec!["out.json", "terror", "--stdin"],
            vec!["out.json", "terror", "-"],
        ] {
            let args: Vec<String> = mixed.into_iter().map(String::from).collect();
            let error = parse_replay_save_args(&args).unwrap_err();
            assert!(
                error.to_string().contains("--stdin"),
                "unexpected error for {args:?}: {error:#}"
            );
        }
    }

    #[test]
    fn replay_save_refuses_existing_file_without_modifying_it() {
        let dir = tempfile::tempdir().unwrap();
        let output = dir.path().join("existing.json");
        std::fs::write(&output, b"keep-me").unwrap();

        let error = replay_save_with(
            ReplaySaveArgs {
                output: &output,
                start: seeded(19),
                decisions: DecisionSource::Positional(&[]),
            },
            Cursor::new(b""),
        )
        .unwrap_err();
        assert!(
            error.to_string().contains("Destination") || error.to_string().contains("exists"),
            "unexpected refusal: {error:#}"
        );
        assert_eq!(std::fs::read(&output).unwrap(), b"keep-me");
    }

    #[test]
    fn replay_save_refuses_illegal_decision_and_leaves_no_output_files() {
        let dir = tempfile::tempdir().unwrap();
        let output = dir.path().join("failed.json");
        let given: Vec<String> = ["terror", "not-a-legal-decision"]
            .into_iter()
            .map(String::from)
            .collect();

        let error = replay_save_with(
            ReplaySaveArgs {
                output: &output,
                start: seeded(19),
                decisions: DecisionSource::Positional(&given),
            },
            Cursor::new(b""),
        )
        .unwrap_err();
        let message = format!("{error:#}");
        assert!(
            message.contains("decision 2 of 2") && message.contains("not-a-legal-decision"),
            "unexpected error: {message}"
        );
        assert!(
            !output.exists(),
            "partial save should be removed on failure"
        );
        assert!(
            !previous_path(&output).exists(),
            "partial .previous should be removed on failure"
        );
    }

    /// `--start FILE` writes a save that starts at the position the file describes, in the
    /// shape a save records it, and a refused start names its fault and writes nothing.
    #[test]
    fn replay_save_starts_from_a_described_position() {
        let dir = tempfile::tempdir().unwrap();
        let described = dir.path().join("start.json");
        let output = dir.path().join("rare.json");
        let args: Vec<String> = [
            output.as_path(),
            Path::new("--start"),
            &described,
            Path::new("terror"),
        ]
        .map(|arg: &Path| arg.to_str().unwrap().to_owned())
        .into();
        let written = |start: &Start| {
            std::fs::write(&described, serde_json::to_vec(start).unwrap()).unwrap();
            replay_save_with(parse_replay_save_args(&args).unwrap(), Cursor::new(b""))
        };

        let mut start = Start::prepared(5);
        start.resources = [11, 50, 0, 22];
        let refusal = written(&start).unwrap_err().to_string();
        assert_eq!(
            refusal,
            "26July has 50 Resources, and a faction has at most 49 (R 1.8)."
        );
        assert!(!output.exists());

        start.resources[1] = 9;
        let summary = written(&start).unwrap();
        assert_eq!(
            (&summary["seed"], &summary["revision"]),
            (&5.into(), &1.into())
        );
        let reopened = Session::open(&output, None).unwrap().observe();
        assert_eq!((reopened.revision, reopened.resources), (1, [11, 9, 0, 22]));

        for both in [
            ["--seed", "5", "--start", "a"].as_slice(),
            &["--start", "a", "--seed", "5"],
            &["--start", "a", "--standard"],
        ] {
            let args: Vec<String> = ["out.json"]
                .iter()
                .chain(both)
                .map(|a| a.to_string())
                .collect();
            assert!(parse_replay_save_args(&args).is_err());
        }
    }
}
