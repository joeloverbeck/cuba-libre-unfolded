//! `cuba-dev show-panels`: opens each position of a list on the table, prints the words of its
//! whole panel and names each position that it could not show as asked (#778).
//! docs/agents/seat.md, "Showing panels", says how to use it.
//!
//! Each position gets a folder of its own, a save that `cuba-tools replay-save` writes there,
//! and a table without a seat socket, which reads its requests from a file. All of them can be
//! written before the table opens, since the replay gives the revision that they name.

mod words;

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Map, Value, json};
use std::{
    collections::HashSet,
    fs::{self, File},
    io::{ErrorKind, Read, Write},
    os::fd::AsRawFd,
    path::Path,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
    thread,
    time::Duration,
};
use unfolded_dev_tools::process::{Completion, OwnedChild, install_interrupt_handler, interrupted};

pub const USAGE_LINE: &str =
    "cuba-dev show-panels [--seat-size WIDTHxHEIGHT] PROGRAMS LIST EVIDENCE";

/// How many tables run at once, as many as the native suite's.
const TABLES: usize = 4;
/// How long a replay may take, and a table from its start to its end. The seat's own client
/// waits as long for one reply.
const LIMIT: Duration = Duration::from_secs(180);
/// What a name in a folder holds at most, in bytes.
const NAME_LIMIT: usize = 255;

struct Position {
    name: String,
    seed: u64,
    decisions: Vec<String>,
    /// The components to activate, the hand-over first.
    presses: Vec<String>,
}

impl Position {
    fn read(line: &str) -> Result<Self> {
        let Ok(Value::Object(mut fields)) = serde_json::from_str(line) else {
            bail!("a position is a JSON object");
        };
        let Value::String(name) = needed(&mut fields, "name")? else {
            bail!("`name` is no text");
        };
        let seed = needed(&mut fields, "seed")?;
        let seed = seed
            .as_u64()
            .with_context(|| format!("`seed` is no seed of the deck: {seed}"))?;
        let decisions = needed(&mut fields, "decisions")?;
        let decisions = texts("decisions", decisions)?;
        let mut presses = vec![];
        match fields.remove("hand_over") {
            None => {}
            Some(Value::String(faction)) => presses.push(format!("seat:{faction}:hand-over")),
            Some(other) => bail!("`hand_over` names no faction: {other}"),
        }
        if let Some(components) = fields.remove("presses") {
            presses.extend(texts("presses", components)?);
        }
        if let Some(unknown) = fields.keys().next() {
            bail!("unknown field `{unknown}`");
        }
        ensure!(
            !matches!(name.as_str(), "" | "." | "..") && !name.contains(is_no_name),
            "{name:?} names no file"
        );
        ensure!(
            name.len() <= NAME_LIMIT,
            "{name:?} is {} bytes long, and a file name holds at most {NAME_LIMIT}",
            name.len()
        );
        Ok(Self {
            name,
            seed,
            decisions,
            presses,
        })
    }
}

fn is_no_name(c: char) -> bool {
    c == '/' || c.is_control()
}

fn needed(fields: &mut Map<String, Value>, field: &str) -> Result<Value> {
    fields
        .remove(field)
        .with_context(|| format!("`{field}` is missing"))
}

fn texts(field: &str, list: Value) -> Result<Vec<String>> {
    let texts = list.as_array().and_then(|list| {
        list.iter()
            .map(|item| item.as_str().map(str::to_owned))
            .collect()
    });
    texts.with_context(|| format!("`{field}` is no list of texts: {list}"))
}

/// The positions of `list`, one JSON object on each line that is not blank or a comment.
fn positions(list: &str) -> Result<Vec<Position>> {
    let mut positions: Vec<Position> = vec![];
    let mut names = HashSet::new();
    for (index, line) in list.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let position = Position::read(line).and_then(|position| {
            let new = names.insert(position.name.clone());
            ensure!(new, "{:?} is named twice", position.name);
            Ok(position)
        });
        positions.push(position.with_context(|| format!("line {}", index + 1))?);
    }
    ensure!(!positions.is_empty(), "the list holds no position");
    Ok(positions)
}

/// The size a capture is asked at, as the game's `--seat-size` takes it.
fn seat_size(text: &str) -> Result<[u32; 2]> {
    text.split_once('x')
        .and_then(|(width, height)| Some([width.parse().ok()?, height.parse().ok()?]))
        .with_context(|| format!("--seat-size needs WIDTHxHEIGHT, not {text}"))
}

/// What says which build a program is.
fn build(program: &Path) -> Result<String> {
    let changed = fs::metadata(program)?.modified()?;
    let minutes = changed.elapsed().unwrap_or_default().as_secs() / 60;
    let revision = match fs::read_to_string(program.with_file_name("revision")) {
        Ok(revision) => format!("packaged at {}", revision.trim()),
        Err(_) => "no revision beside it".into(),
    };
    Ok(format!(
        "{} (changed {minutes} min ago; {revision})",
        program.display()
    ))
}

/// How a program ended, or that it ran past its limit and was ended.
enum End {
    Exited(std::process::ExitStatus),
    Late(Duration),
}

/// Runs `program` from `input` to its end, with its output and its messages in two files.
fn finish(
    program: &Path,
    args: &[&str],
    input: std::process::Stdio,
    [output, messages]: [&Path; 2],
    limit: Duration,
) -> Result<End> {
    // `setpriv` becomes the program, which the kernel then ends when this process dies, also
    // from a signal that it cannot catch.
    let mut command = Command::new("setpriv");
    command
        .args(["--pdeathsig", "KILL", "--"])
        .arg(program)
        .args(args)
        .stdin(input)
        .stdout(File::create(output)?)
        .stderr(File::create(messages)?);
    if interrupted() {
        bail!("interrupted");
    }
    let mut child = OwnedChild::spawn(&mut command)
        .with_context(|| format!("starting {}", program.display()))?;
    // Dropped on each way out, the child is ended if it still runs.
    match child.wait(limit)? {
        Completion::Exited(status) => Ok(End::Exited(status)),
        Completion::TimedOut => {
            child.cleanup()?;
            Ok(End::Late(limit))
        }
        Completion::Interrupted => bail!("interrupted"),
    }
}

/// The last lines of a program's messages: an error stands at the end, and a panic's reason on
/// the line after the one that names its place.
fn last_words(messages: &Path) -> Result<String> {
    let messages = String::from_utf8_lossy(&fs::read(messages)?).into_owned();
    let mut lines: Vec<&str> = messages
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .rev()
        .take(3)
        .collect();
    lines.reverse();
    Ok(lines.join(" | "))
}

struct Setup<'a> {
    game: &'a str,
    tools: &'a str,
    evidence: &'a Path,
    size: [u32; 2],
    limit: Duration,
}

impl Setup<'_> {
    /// The panel's words, or why the position could not be shown as asked.
    fn show(&self, position: &Position) -> Result<String> {
        let folder = self.evidence.join(&position.name);
        // A socket's path holds at most 107 bytes. This one names the folder in a few of them,
        // however long its own path is, for as long as the folder is open here.
        let open = File::open(&folder)?;
        let socket = format!(
            "/proc/{}/fd/{}/player.sock",
            std::process::id(),
            open.as_raw_fd()
        );
        let save = utf8(&folder.join("save.json"))?;
        let revision = self.replay(position, &folder, &save)?;
        let capture = folder.join("table.png");
        let requests = requests(&position.presses, revision, &utf8(&capture)?);
        let lines: String = requests
            .iter()
            .map(|request| format!("{request}\n"))
            .collect();
        let asked = folder.join("requests.jsonl");
        fs::write(&asked, lines)?;

        let [replies, messages] = ["replies.jsonl", "table.log"].map(|name| folder.join(name));
        let [width, height] = self.size;
        let end = finish(
            Path::new(self.game),
            &[
                "--cards",
                &cards()?,
                "--save",
                &save,
                "--agent-seat",
                "--seat-size",
                &format!("{width}x{height}"),
                "--player-socket",
                &socket,
            ],
            File::open(&asked)?.into(),
            [&replies, &messages],
            self.limit,
        )?;
        let end = match end {
            End::Exited(status) if status.success() => None,
            End::Exited(status) => {
                let words = last_words(&messages)?;
                let colon = if words.is_empty() { "" } else { ": " };
                Some(format!("the table ended with {status}{colon}{words}"))
            }
            End::Late(limit) => Some(format!("no answer within {} s", limit.as_secs())),
        };
        let replies = fs::read(&replies)?;
        let reply = settled(
            &requests,
            &String::from_utf8_lossy(&replies),
            revision,
            end.as_deref(),
        )?;
        fs::write(folder.join("reply.json"), format!("{reply}\n"))?;
        ensure!(
            png_size(&capture) == Some(self.size),
            "table.png is no capture of {width}x{height}"
        );
        Ok(format!(
            "\n== {} (seed {}, revision {revision})\n{}",
            position.name,
            position.seed,
            words::surfaces(&reply["table"])?
        ))
    }

    /// Writes the position's save and gives its revision.
    fn replay(&self, position: &Position, folder: &Path, save: &str) -> Result<u64> {
        let [summary, messages] = ["replay.json", "replay.log"].map(|name| folder.join(name));
        let seed = position.seed.to_string();
        let mut args = vec!["replay-save", save, "--seed", &seed];
        args.extend(position.decisions.iter().map(String::as_str));
        let input = std::process::Stdio::null();
        let tools = Path::new(self.tools);
        match finish(tools, &args, input, [&summary, &messages], self.limit)? {
            End::Exited(status) if status.success() => {}
            End::Exited(_) => bail!("{}", last_words(&messages)?),
            End::Late(limit) => bail!("not replayed within {} s", limit.as_secs()),
        }
        let summary: Value = serde_json::from_str(&fs::read_to_string(&summary)?)
            .context("reading what cuba-tools replayed")?;
        // A decision such as `--stdin` would be read as an option of the command.
        ensure!(
            summary["decisions"] == json!(position.decisions.len()),
            "{} decisions given, but cuba-tools replayed {}",
            position.decisions.len(),
            summary["decisions"]
        );
        summary["revision"]
            .as_u64()
            .context("cuba-tools gave no revision")
    }
}

fn utf8(path: &Path) -> Result<String> {
    let path = path.to_str().map(str::to_owned);
    path.context("a path of the evidence is not UTF-8")
}

/// The private card directory, found as a packaged `play.sh` finds it.
fn cards() -> Result<String> {
    let set = |name| std::env::var(name).ok().filter(|value| !value.is_empty());
    if let Some(cards) = set("CUBA_TEST_CARDS") {
        return Ok(cards);
    }
    let data = set("XDG_DATA_HOME").or_else(|| Some(set("HOME")? + "/.local/share"));
    let data = data.context("neither CUBA_TEST_CARDS nor HOME is set")?;
    Ok(data + "/cuba-libre-unfolded/cards")
}

/// What a table is asked: each press and then to settle, the capture and the end.
fn requests(presses: &[String], revision: u64, capture: &str) -> Vec<Value> {
    let settle = json!({"op": "settle"});
    let mut requests = vec![];
    for component in presses {
        requests.push(json!({"op": "activate", "revision": revision, "component": component}));
        requests.push(settle.clone());
    }
    if requests.is_empty() {
        requests.push(settle);
    }
    requests.push(json!({"op": "capture", "path": capture}));
    requests.push(json!({"op": "quit"}));
    requests
}

/// The last settled reply, when the table answered every request as it should. `end` says how
/// the table ended, unless it ended well.
fn settled(requests: &[Value], replies: &str, revision: u64, end: Option<&str>) -> Result<Value> {
    let mut replies = replies.lines();
    let mut settled = Value::Null;
    let mut pressed = "";
    for request in std::iter::once(&Value::Null).chain(requests) {
        let (asked, wanted) = match request["op"].as_str() {
            None => ("opening the table".into(), "ready"),
            Some("activate") => (request.to_string(), "activated"),
            Some("settle") => (request.to_string(), "settled"),
            Some("capture") => ("the capture".into(), "captured"),
            Some(_) => ("the end".into(), "bye"),
        };
        let Some(line) = replies.next() else {
            bail!(
                "{asked}: {}",
                end.unwrap_or("the table ended without an answer")
            );
        };
        // Cut short if the table was ended while it wrote.
        let reply: Value = serde_json::from_str(line).map_err(|_| {
            anyhow::anyhow!(
                "{asked}: {}",
                end.unwrap_or("an answer that cannot be read")
            )
        })?;
        let status = reply["status"].as_str().unwrap_or("no status");
        if status != wanted {
            let pending = reply["pending"].as_array().into_iter().flatten();
            let pending: Vec<_> = pending.filter_map(Value::as_str).collect();
            let why = reply["error"].as_str().map(str::to_owned);
            bail!("{asked}: {status}: {}", why.unwrap_or(pending.join(", ")));
        }
        match wanted {
            "activated" => pressed = request["component"].as_str().unwrap_or_default(),
            "settled" => {
                handed_over(pressed, &reply["table"])?;
                ensure!(
                    reply["revision"] == json!(revision),
                    "a press moved the match from revision {revision} to {}: put the choice in \
                     `decisions`",
                    reply["revision"]
                );
                settled = reply;
            }
            _ => {}
        }
    }
    if let Some(end) = end {
        bail!("after its last reply {end}");
    }
    Ok(settled)
}

/// The seat answers `activated` to a hand-over that failed (#769), so the faction's drawn card
/// decides.
fn handed_over(pressed: &str, table: &Value) -> Result<()> {
    let Some(faction) = pressed
        .strip_prefix("seat:")
        .and_then(|rest| rest.strip_suffix(":hand-over"))
    else {
        return Ok(());
    };
    let state = format!("seat:{faction}-state");
    let says = table["seat_cards"]["parts"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|part| part["part"] == json!(state))
        .map_or(&Value::Null, |part| &part["text"]);
    ensure!(
        says == "Awaiting an agent",
        "{faction} was not handed over: its card says {says}, and the notice says {}",
        table["notice"]
    );
    Ok(())
}

/// The size that a PNG file's first bytes give.
fn png_size(path: &Path) -> Option<[u32; 2]> {
    let mut head = [0; 24];
    File::open(path).ok()?.read_exact(&mut head).ok()?;
    head.starts_with(b"\x89PNG\r\n\x1a\n").then(|| {
        [16, 20].map(|at| u32::from_be_bytes(head[at..at + 4].try_into().expect("four bytes")))
    })
}

fn execute(args: &[String], limit: Duration, out: &mut impl Write) -> Result<u8> {
    let (size, args) = match args {
        [flag, size, rest @ ..] if flag == "--seat-size" => (seat_size(size)?, rest),
        // The owner's display (docs/agents/seat.md, "The owner's display").
        _ => ([3840, 2160], args),
    };
    let [programs, list, evidence] = args else {
        bail!("usage: {USAGE_LINE}");
    };
    let program = |name: &str| {
        let path = Path::new(programs).join(name);
        let path = path
            .canonicalize()
            .with_context(|| format!("finding {}", path.display()))?;
        anyhow::Ok((utf8(&path)?, build(&path)?))
    };
    let (game, tools) = (program("cuba-libre")?, program("cuba-tools")?);
    let text = fs::read_to_string(list).with_context(|| format!("reading {list}"))?;
    let positions = positions(&text).with_context(|| format!("reading {list}"))?;

    match fs::read_dir(evidence) {
        Ok(mut held) => ensure!(
            held.next().is_none(),
            "{evidence} already holds files; name a new folder"
        ),
        Err(error) if error.kind() == ErrorKind::NotFound => fs::create_dir_all(evidence)
            .with_context(|| format!("creating the folder {evidence}"))?,
        Err(error) => return Err(error).with_context(|| format!("reading {evidence}")),
    }
    let evidence = Path::new(evidence).canonicalize()?;
    for position in &positions {
        let folder = evidence.join(&position.name);
        fs::create_dir(&folder).with_context(|| format!("creating {}", folder.display()))?;
    }
    writeln!(out, "game: {}\ntools: {}", game.1, tools.1)?;
    writeln!(out, "evidence: {}", evidence.display())?;

    let setup = Setup {
        game: &game.0,
        tools: &tools.0,
        evidence: &evidence,
        size,
        limit,
    };
    let shown = show_all(&setup, &positions);

    let mut failed = vec![];
    for (position, shown) in positions.iter().zip(&shown) {
        match shown {
            Ok(panel) => write!(out, "{panel}")?,
            Err(reason) => failed.push(format!("not shown: {}: {reason:#}", position.name)),
        }
    }
    let count = positions.len();
    let plural = if count == 1 { "" } else { "s" };
    writeln!(
        out,
        "\n{count} position{plural} asked for, {} shown",
        count - failed.len()
    )?;
    for failure in &failed {
        writeln!(out, "{failure}")?;
    }
    Ok(match failed.is_empty() {
        true => 0,
        false if interrupted() => 130,
        false => 1,
    })
}

/// What became of each position, in the list's order.
fn show_all(setup: &Setup, positions: &[Position]) -> Vec<Result<String>> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut shown = vec![];
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(position) = positions.get(index) else {
                return shown;
            };
            shown.push((index, setup.show(position)));
        }
    };
    // The kernel ends a table when the thread that started it ends (`finish`). A worker waits
    // for its table before it takes another position or ends.
    let mut shown = thread::scope(|scope| {
        let workers: Vec<_> = (0..TABLES).map(|_| scope.spawn(work)).collect();
        let mut shown = vec![];
        for worker in workers {
            shown.extend(worker.join().expect("a worker does not panic"));
        }
        shown
    });
    shown.sort_by_key(|(index, _)| *index);
    shown.into_iter().map(|(_, shown)| shown).collect()
}

fn run_to(args: &[String], out: &mut impl Write) -> u8 {
    install_interrupt_handler()
        .and_then(|()| execute(args, LIMIT, out))
        .unwrap_or_else(|err| {
            eprintln!("cuba-dev show-panels: {err:#}");
            2
        })
}

pub fn run(args: &[String]) -> u8 {
    run_to(args, &mut std::io::stdout())
}

#[cfg(test)]
#[path = "show_panels/tests.rs"]
mod tests;
