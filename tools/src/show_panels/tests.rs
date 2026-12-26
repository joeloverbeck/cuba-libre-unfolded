//! The command against a stand-in for the game and its tools, so no test needs a graphics card.
//! The stand-in is this test program, started again: [`Fixture::new`] writes the scripts that
//! start it. It keeps the seat's rules that the command relies on, and a decision that opens
//! with `fault:` makes it go wrong in one way.

use super::*;
use serde_json::json;
use std::{
    io::{BufRead, Write},
    os::unix::net::UnixListener,
    path::PathBuf,
    process::{Child, Stdio},
    time::Instant,
};

/// Names the program that a started copy of this test program stands in for.
const ROLE: &str = "CUBA_DEV_STAND_IN";
/// The folder where a stand-in for the game leaves its process id, by the name of its position.
const RUNNING: &str = "CUBA_DEV_STAND_IN_RUNNING";
/// Longer than any test waits for a stand-in that never answers.
const FOREVER: Duration = Duration::from_secs(600);

/// Not a test of its own: does nothing unless a script of [`Fixture::new`] started it.
#[test]
fn stand_in() {
    let Ok(role) = std::env::var(ROLE) else {
        return;
    };
    let args: Vec<String> = std::env::args().skip_while(|a| a != "--").skip(1).collect();
    std::process::exit(match role.as_str() {
        "cuba-libre" => game(&args),
        "cuba-tools" => tools(&args),
        "cuba-dev" => run_to(&args, &mut output()).into(),
        other => panic!("no stand-in for {other}"),
    });
}

/// The output that a script of [`Fixture::new`] was started with: the test harness prints to
/// stdout too.
fn output() -> fs::File {
    let out = fs::OpenOptions::new().append(true).open("/dev/fd/3");
    out.expect("the output")
}

fn say(line: &Value) {
    writeln!(output(), "{line}").expect("a line of output");
}

fn tools(args: &[String]) -> i32 {
    let [command, save, flag, seed, decisions @ ..] = args else {
        panic!("{args:?}");
    };
    assert_eq!((command.as_str(), flag.as_str()), ("replay-save", "--seed"));
    if let Some(at) = decisions.iter().position(|d| d == "nonsense") {
        eprintln!(
            "cuba-tools: decision {} of {} (\"nonsense\") at revision {at}: Stale or unknown \
             choice identity.",
            at + 1,
            decisions.len()
        );
        return 1;
    }
    // `replay-save --stdin` reads its decisions there instead.
    let read = decisions.iter().filter(|d| *d != "--stdin").count();
    fs::write(save, json!(decisions).to_string()).expect("the save");
    say(&json!({"decisions": read, "revision": read, "seed": seed}));
    0
}

fn part(name: &str, text: Option<&str>, [left, top]: [f64; 2]) -> Value {
    json!({"part": name, "text": text, "bounds": [left, top, left + 10., top + 10.]})
}

/// The stand-in's table. Its replies have the shape and the part names of the real table's
/// (#778). The words and places are examples, many of them cut short or made up.
struct StandIn {
    decisions: Vec<String>,
    socket: String,
    revision: usize,
    handed: Option<String>,
    notice: String,
    popover: Value,
    tag: Vec<Value>,
}

impl StandIn {
    fn fault(&self, name: &str) -> bool {
        self.decisions.iter().any(|d| d == &format!("fault:{name}"))
    }

    fn activate(&mut self, component: &str) -> (&'static str, Option<String>) {
        if let Some(faction) = component
            .strip_prefix("seat:")
            .and_then(|rest| rest.strip_suffix(":hand-over"))
        {
            // The seat answers `activated` either way (#769).
            match UnixListener::bind(&self.socket) {
                Err(error) => self.notice = format!("Cannot hand a faction over: {error}"),
                Ok(_) if self.fault("hand-over") => {
                    self.notice = "Cannot hand a faction over: another game answers".into();
                }
                Ok(_) => {
                    self.notice = format!("{faction} is handed over");
                    self.handed = Some(faction.to_owned());
                }
            }
            return ("activated", None);
        }
        match component {
            "space:santiago" => {
                self.popover = json!({
                    "kind": "space", "space": "santiago", "piece": null,
                    "parts": [
                        part("popover-header", None, [1841., 1127.]),
                        part("popover-commit-label", Some("Pay 2 · Assault"), [1960., 1449.]),
                        part("popover-note:0", Some("No pieces\naffected."), [1895., 1405.]),
                        part("popover-results-label:on-commit", Some("ON COMMIT"), [1895., 1266.]),
                    ],
                    "card": {
                        "kind": "space", "space": "santiago", "piece": null, "revision": 3,
                        "cancel": true, "stepper": null,
                        "title": "Santiago de Cuba", "subtitle": "City", "footer": "Choose a row.",
                        "rows": [{
                            "button": "Pay 2 · Assault", "choice": "3:assault:santiago:none",
                            "chosen": true, "head": "Removes nothing", "kind": "Assault",
                            "lines": [
                                ["on-commit-result", "Government Resources 6 → 4"],
                                ["rule-note", "No pieces affected."],
                            ],
                            "mark": "selectable", "owner": "Government",
                            "remedies": ["Transfer Resources", "Withdraw"],
                        }],
                        "rally": {"preview": {"control": "Control stays.", "resources": [6, 4]}},
                    },
                });
            }
            "option:end-assault" => {
                self.tag = vec![
                    part(
                        "briefing-value:OPTION",
                        Some("Pay for a\nspace."),
                        [2169., 580.],
                    ),
                    part("briefing-title", Some("Finish Assault"), [2169., 505.]),
                    part("briefing-pin", None, [2868., 465.]),
                    part("briefing-tab:kidnap", None, [2169., 470.]),
                    part("briefing-chips:IN THIS TASK", None, [2169., 640.]),
                    part("briefing-chip:Resolve one space", None, [2170., 640.]),
                ];
            }
            "popover:commit" => self.revision += 1,
            "space:covered" => return ("missed", Some("The pointer is over area:cards.".into())),
            _ => {
                return (
                    "refused",
                    Some(format!("Nothing shown is named {component}")),
                );
            }
        }
        ("activated", None)
    }

    fn table(&self) -> Value {
        let mut choice_parts = vec![
            part("choice-commit", None, [2969., 1471.]),
            part(
                "choice-heading",
                Some("Government · Assault"),
                [3020., 510.],
            ),
            part("choice-heading-emblem", None, [2969., 513.]),
            part(
                "option:withdraw-request-label",
                Some("Withdraw request"),
                [2995., 644.],
            ),
            part(
                "section:event",
                Some("EVENT · CARD 17, ALBERTO BAYO"),
                [2969., 694.],
            ),
            part("pill:withdraw-request", Some("FREE"), [2969., 644.]),
        ];
        choice_parts.extend(self.tag.clone());
        let mut seats = vec![];
        for faction in ["government", "26july", "directorio", "syndicate"] {
            let awaits = self.handed.as_deref() == Some(faction);
            let state = if awaits {
                "Awaiting an agent"
            } else {
                "You play it"
            };
            seats.push(part(
                &format!("seat:{faction}-state"),
                Some(state),
                [2012., 2014.],
            ));
        }
        if let Some(faction) = &self.handed {
            let title = format!("{faction}: Awaiting an agent");
            seats.push(part("seat-strip-title", Some(&title), [3085., 1438.]));
            seats.push(part("seat-strip-mark", None, [2993., 1447.]));
        }
        let die = if self.decisions.iter().any(|d| d == "kidnap:roll") {
            json!({"face": 3, "text": [
                part("kidnap-result title", Some("26July rolls 3"), [2975., 1350.]),
                part("panel title", Some("26July · Kidnap"), [2975., 509.]),
            ]})
        } else {
            Value::Null
        };
        json!({
            "choice_parts": choice_parts, "seat_cards": {"parts": seats}, "die": die,
            "popover": self.popover, "notice": self.notice,
        })
    }

    fn reply(&self, status: &str, error: Option<String>) -> Value {
        json!({
            "ok": error.is_none(), "status": status, "error": error, "revision": self.revision,
            "pending": if status == "unsettled" { json!(["piece flip"]) } else { json!([]) },
            "table": self.table(),
        })
    }
}

/// The first bytes of a PNG file, which give its size.
fn png([width, height]: [u32; 2]) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    bytes.extend(width.to_be_bytes());
    bytes.extend(height.to_be_bytes());
    bytes
}

fn game(args: &[String]) -> i32 {
    let value = |flag: &str| {
        let at = args.iter().position(|a| a == flag).expect(flag);
        args[at + 1].clone()
    };
    assert!(args.iter().any(|a| a == "--agent-seat"));
    assert!(!args.iter().any(|a| a == "--socket"), "{args:?}");
    let save = PathBuf::from(value("--save"));
    let decisions: Vec<String> =
        serde_json::from_str(&fs::read_to_string(&save).expect("the save")).expect("decisions");
    let name = save.parent().unwrap().file_name().unwrap().to_owned();
    let running = std::env::var_os(RUNNING).map(|folder| Path::new(&folder).join(name));
    if let Some(file) = &running {
        fs::write(file, std::process::id().to_string()).expect("the process id");
    }
    let mut table = StandIn {
        revision: decisions.len(),
        decisions,
        socket: value("--player-socket"),
        handed: None,
        notice: String::new(),
        popover: Value::Null,
        tag: vec![],
    };
    if table.fault("counted") {
        // Holds until four tables have been open at once, then counts them: a fifth would show.
        let folder = running.as_ref().unwrap().parent().unwrap().to_owned();
        let open = || fs::read_dir(&folder).unwrap().count();
        let four = folder.with_file_name("four");
        let deadline = Instant::now() + Duration::from_secs(20);
        while !four.exists() && Instant::now() < deadline {
            if open() >= 4 {
                fs::write(&four, "").expect("the sign");
            }
            thread::sleep(Duration::from_millis(5));
        }
        thread::sleep(Duration::from_millis(100));
        fs::write(save.with_file_name("open"), open().to_string()).expect("the count");
    }
    if table.fault("never-opens") {
        thread::sleep(FOREVER);
    }
    if table.fault("no-table") {
        say(&json!({"ok": false, "status": "refused", "error": "The card directory is empty"}));
        eprintln!("cuba-libre: The card directory is empty");
        return 1;
    }
    say(&table.reply("ready", None));
    let mut stopped = false;
    for line in std::io::stdin().lock().lines() {
        let request: Value = serde_json::from_str(&line.expect("a request")).expect("a request");
        let (status, error) = match request["op"].as_str().expect("an op") {
            "activate" if stopped => ("skipped", Some("An earlier request was refused".into())),
            "activate" if request["revision"] != json!(table.revision) => {
                ("refused", Some("Stale revision".into()))
            }
            "activate" => table.activate(request["component"].as_str().expect("a component")),
            "settle" if table.fault("hangs") => {
                thread::sleep(FOREVER);
                return 1;
            }
            "settle" if table.fault("crashes") => {
                eprintln!("INFO one\nthread 'main' panicked at src/x.rs:1:2:\nno such piece");
                return 101;
            }
            "settle" if table.fault("unsettled") => ("unsettled", None),
            "settle" => ("settled", None),
            "capture" => {
                let path = request["path"].as_str().expect("a path");
                let size = value("--seat-size");
                let (width, height) = size.split_once('x').expect("a size");
                let size = [width, height].map(|n| n.parse().expect("a number"));
                if table.fault("small-capture") {
                    fs::write(path, png([640, 480])).expect("the capture");
                } else if !table.fault("no-capture") {
                    fs::write(path, png(size)).expect("the capture");
                }
                ("captured", None)
            }
            "quit" => ("bye", None),
            other => panic!("{other}"),
        };
        stopped |= matches!(status, "refused" | "missed");
        say(&table.reply(status, error));
        if status == "bye" {
            break;
        }
    }
    if let Some(file) = &running {
        fs::remove_file(file).expect("the process id");
    }
    if table.fault("bad-end") { 139 } else { 0 }
}

struct Fixture {
    folder: tempfile::TempDir,
}

impl Fixture {
    fn new() -> Self {
        let folder = tempfile::tempdir().expect("a scratch folder");
        let fixture = Self { folder };
        fs::create_dir(fixture.path("programs")).expect("the programs' folder");
        fs::create_dir(fixture.path("running")).expect("the folder of process ids");
        for role in ["cuba-libre", "cuba-tools", "cuba-dev"] {
            let script = format!(
                "#!/bin/sh\nexport {ROLE}={role} {RUNNING}='{}'\nexec '{}' --exact \
                 show_panels::tests::stand_in --nocapture -- \"$@\" 3>&1 >/dev/null\n",
                fixture.path("running").display(),
                std::env::current_exe().expect("this program").display(),
            );
            let text = fixture.path(role);
            fs::write(&text, script).expect("a script");
            // Written by a process of its own: one that this process still held open for
            // writing, in a child that another test just forked, could not be started.
            let status = Command::new("install")
                .args(["-m", "755"])
                .args([text, fixture.path("programs").join(role)])
                .status();
            assert!(status.expect("install").success());
        }
        fixture
    }

    fn path(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    /// The arguments for these positions, with their evidence in `evidence`.
    fn args(&self, positions: &[Value], evidence: &Path) -> Vec<String> {
        let list = self.path("positions.jsonl");
        let lines: Vec<String> = positions.iter().map(Value::to_string).collect();
        fs::write(&list, lines.join("\n")).expect("the list");
        [
            Path::new("--seat-size"),
            Path::new("1920x1080"),
            &self.path("programs"),
            &list,
            evidence,
        ]
        .map(|arg| arg.to_str().expect("a UTF-8 path").to_owned())
        .to_vec()
    }

    fn show(&self, positions: &[Value]) -> (u8, String) {
        self.show_within(positions, Duration::from_secs(60))
    }

    fn show_within(&self, positions: &[Value], limit: Duration) -> (u8, String) {
        let args = self.args(positions, &self.path("evidence"));
        let mut out = vec![];
        let status = execute(&args, limit, &mut out).expect("the list is sound");
        (status, String::from_utf8(out).expect("UTF-8"))
    }

    fn refusal(&self, positions: &[Value]) -> String {
        let args = self.args(positions, &self.path("evidence"));
        self.refusal_of(&args)
    }

    /// Refused, with no table opened.
    fn refusal_of(&self, args: &[String]) -> String {
        let mut out = vec![];
        let error = execute(args, Duration::from_secs(60), &mut out).expect_err("a refusal");
        assert_eq!(String::from_utf8(out).unwrap(), "");
        format!("{error:#}")
    }

    /// Starts the command as a process of its own.
    fn start(&self, positions: &[Value]) -> Child {
        let args = self.args(positions, &self.path("evidence"));
        Command::new(self.path("programs").join("cuba-dev"))
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the command")
    }

    /// The process id of a position's table, once it runs.
    fn table_of(&self, position: &str) -> u32 {
        let file = self.path("running").join(position);
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            if let Some(id) = fs::read_to_string(&file)
                .ok()
                .and_then(|id| id.parse().ok())
            {
                return id;
            }
            assert!(
                Instant::now() < deadline,
                "{position}'s table never started"
            );
            thread::sleep(Duration::from_millis(10));
        }
    }
}

fn position(name: &str, decisions: &[&str]) -> Value {
    json!({"name": name, "seed": 5, "decisions": decisions})
}

fn runs(process: u32) -> bool {
    fs::read_to_string(format!("/proc/{process}/stat"))
        .is_ok_and(|stat| !stat.rsplit(')').next().unwrap().starts_with(" Z"))
}

fn ends(process: u32) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);
    while runs(process) && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
    !runs(process)
}

/// The panel as the command prints it when nothing was pressed.
const PANEL: &str = "\
panel:
  choice-heading                 Government · Assault
  pill:withdraw-request          FREE
  option:withdraw-request-label  Withdraw request
  section:event                  EVENT · CARD 17, ALBERTO BAYO
  (no words: choice-heading-emblem, choice-commit)
";

#[test]
fn each_position_prints_its_whole_panel_from_the_top_and_keeps_its_evidence() {
    let fixture = Fixture::new();
    let (status, out) = fixture.show(&[
        position("as-26", &["pass", "wait"]),
        position("the opening", &[]),
    ]);
    assert_eq!(status, 0, "{out}");
    let programs = fixture.path("programs").canonicalize().unwrap();
    let evidence = fixture.path("evidence").canonicalize().unwrap();
    let [game, tools, folder, rest] = out.splitn(4, '\n').collect::<Vec<_>>()[..] else {
        panic!("{out}");
    };
    for (line, name) in [(game, "cuba-libre"), (tools, "cuba-tools")] {
        let program = programs.join(name);
        assert!(line.contains(&*program.to_string_lossy()), "{line}");
        assert!(
            line.ends_with("(changed 0 min ago; no revision beside it)"),
            "{line}"
        );
    }
    assert_eq!(folder, format!("evidence: {}", evidence.display()));
    assert_eq!(
        rest,
        format!(
            "\n== as-26 (seed 5, revision 2)\n{PANEL}\
             \n== the opening (seed 5, revision 0)\n{PANEL}\
             \n2 positions asked for, 2 shown\n"
        )
    );
    for name in ["as-26", "the opening"] {
        let file = |file| evidence.join(name).join(file);
        let mut files: Vec<_> = fs::read_dir(evidence.join(name))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        files.sort();
        assert_eq!(
            files,
            [
                "replay.json",
                "replay.log",
                "replies.jsonl",
                "reply.json",
                "requests.jsonl",
                "save.json",
                "table.log",
                "table.png"
            ]
        );
        assert_eq!(fs::read(file("table.png")).unwrap(), png([1920, 1080]));
        let reply: Value = serde_json::from_slice(&fs::read(file("reply.json")).unwrap()).unwrap();
        assert_eq!(reply["status"], "settled");
        assert!(reply["table"]["choice_parts"].is_array());
    }
}

#[test]
fn a_package_names_the_revision_it_was_built_from() {
    let fixture = Fixture::new();
    fs::write(fixture.path("programs/revision"), "557deeed\n").unwrap();
    let (_, out) = fixture.show(&[position("a", &[])]);
    let named = out
        .matches("(changed 0 min ago; packaged at 557deeed)")
        .count();
    assert_eq!(named, 2, "{out}");
}

#[test]
fn a_hand_over_and_presses_print_the_strip_the_popover_and_the_briefing_tag() {
    let fixture = Fixture::new();
    let (status, out) = fixture.show(&[json!({
        "name": "all", "seed": 5, "decisions": ["pass"], "hand_over": "syndicate",
        "presses": ["option:end-assault", "space:santiago"],
    })]);
    assert_eq!(status, 0, "{out}");
    let (_, shown) = out
        .split_once("== all (seed 5, revision 1)\n")
        .expect("the position");
    assert_eq!(
        shown,
        "\
panel:
  choice-heading                 Government · Assault
  pill:withdraw-request          FREE
  option:withdraw-request-label  Withdraw request
  section:event                  EVENT · CARD 17, ALBERTO BAYO
  seat-strip-title               syndicate: Awaiting an agent
  (no words: choice-heading-emblem, seat-strip-mark, choice-commit)
briefing tag:
  briefing-tab:kidnap              kidnap
  briefing-title                   Finish Assault
  briefing-value:OPTION            Pay for a ⏎ space.
  briefing-chip:Resolve one space  Resolve one space
  (no words: briefing-pin, briefing-chips:IN THIS TASK)
popover of santiago (space):
  title                            Santiago de Cuba
  subtitle                         City
  rows[0].head                     Removes nothing
  rows[0].kind                     Assault
  rows[0].mark                     selectable
  rows[0].chosen                   true
  rows[0].lines[0]                 on-commit-result · Government Resources 6 → 4
  rows[0].lines[1]                 rule-note · No pieces affected.
  rows[0].remedies                 Transfer Resources · Withdraw
  rows[0].button                   Pay 2 · Assault
  rally.preview.control            Control stays.
  rally.preview.resources          6 · 4
  cancel                           true
  footer                           Choose a row.
  popover-results-label:on-commit  ON COMMIT
  (a caption that the reply lacks stands in table.png alone)

1 position asked for, 1 shown
"
    );
    let requests = fs::read_to_string(fixture.path("evidence/all/requests.jsonl")).unwrap();
    let requests: Vec<Value> = requests
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let asked: Vec<&str> = requests
        .iter()
        .map(|request| {
            let component = request["component"].as_str();
            component.unwrap_or(request["op"].as_str().unwrap())
        })
        .collect();
    assert_eq!(
        asked,
        [
            "seat:syndicate:hand-over",
            "settle",
            "option:end-assault",
            "settle",
            "space:santiago",
            "settle",
            "capture",
            "quit"
        ]
    );
}

#[test]
fn a_die_on_the_panel_prints_its_words_in_their_place() {
    let fixture = Fixture::new();
    let (status, out) = fixture.show(&[position("rolled", &["kidnap:roll"])]);
    assert_eq!(status, 0, "{out}");
    let (_, shown) = out.split_once("panel:\n").expect("the panel");
    assert_eq!(
        shown,
        "  \
  panel title                    26July · Kidnap
  choice-heading                 Government · Assault
  pill:withdraw-request          FREE
  option:withdraw-request-label  Withdraw request
  section:event                  EVENT · CARD 17, ALBERTO BAYO
  kidnap-result title            26July rolls 3
  (no words: choice-heading-emblem, choice-commit)

1 position asked for, 1 shown
"
    );
}

#[test]
fn a_position_that_fails_is_named_with_its_reason_and_the_others_still_run() {
    let pressing = |name: &str, decisions: &[&str], presses: &[&str]| {
        let mut position = position(name, decisions);
        position["presses"] = json!(presses);
        position
    };
    let handing = |name: &str, decisions: &[&str]| {
        let mut position = position(name, decisions);
        position["hand_over"] = json!("directorio");
        position
    };
    let settle = r#"{"op":"settle"}"#;
    let activate = |revision: usize, component: &str| {
        format!(r#"{{"component":"{component}","op":"activate","revision":{revision}}}"#)
    };
    let cases = [
        (
            position("not replayed", &["pass", "nonsense"]),
            "cuba-tools: decision 2 of 2 (\"nonsense\") at revision 1: Stale or unknown choice \
             identity."
                .to_owned(),
        ),
        (
            position("read elsewhere", &["--stdin"]),
            "1 decisions given, but cuba-tools replayed 0".to_owned(),
        ),
        (
            position("no table", &["fault:no-table"]),
            "opening the table: refused: The card directory is empty".to_owned(),
        ),
        (
            pressing("refused", &[], &["option:nowhere", "space:santiago"]),
            format!(
                "{}: refused: Nothing shown is named option:nowhere",
                activate(0, "option:nowhere")
            ),
        ),
        (
            pressing("missed", &[], &["space:covered"]),
            format!(
                "{}: missed: The pointer is over area:cards.",
                activate(0, "space:covered")
            ),
        ),
        (
            position("unsettled", &["fault:unsettled"]),
            format!("{settle}: unsettled: piece flip"),
        ),
        (
            position("crashed", &["fault:crashes"]),
            format!(
                "{settle}: the table ended with exit status: 101: INFO one | thread 'main' \
                 panicked at src/x.rs:1:2: | no such piece"
            ),
        ),
        (
            position("bad end", &["fault:bad-end"]),
            "after its last reply the table ended with exit status: 139".to_owned(),
        ),
        (
            position("no capture", &["fault:no-capture"]),
            "table.png is no capture of 1920x1080".to_owned(),
        ),
        (
            position("small capture", &["fault:small-capture"]),
            "table.png is no capture of 1920x1080".to_owned(),
        ),
        (
            handing("not handed over", &["fault:hand-over"]),
            "directorio was not handed over: its card says \"You play it\", and the notice says \
             \"Cannot hand a faction over: another game answers\""
                .to_owned(),
        ),
        (
            pressing("a choice", &[], &["popover:commit"]),
            "a press moved the match from revision 0 to 1: put the choice in `decisions`"
                .to_owned(),
        ),
    ];
    let fixture = Fixture::new();
    let mut positions: Vec<Value> = cases.iter().map(|(position, _)| position.clone()).collect();
    positions.insert(3, position("sound", &["pass"]));
    let (status, out) = fixture.show(&positions);
    assert_eq!(status, 1, "{out}");
    let expected: String = cases
        .iter()
        .map(|(position, reason)| {
            format!(
                "not shown: {}: {reason}\n",
                position["name"].as_str().unwrap()
            )
        })
        .collect();
    let (_, shown) = out.split_once("\n== ").expect("the sound position");
    assert_eq!(
        shown,
        format!("sound (seed 5, revision 1)\n{PANEL}\n13 positions asked for, 1 shown\n{expected}")
    );
}

#[test]
fn a_table_that_does_not_answer_in_time_is_named_and_ended() {
    let fixture = Fixture::new();
    let positions = [
        position("loading", &["fault:never-opens"]),
        position("hanging", &["fault:hangs"]),
    ];
    let limit = Duration::from_secs(2);
    let (loading, hanging, (status, out)) = thread::scope(|scope| {
        let run = scope.spawn(|| fixture.show_within(&positions, limit));
        let tables = (fixture.table_of("loading"), fixture.table_of("hanging"));
        (tables.0, tables.1, run.join().unwrap())
    });
    assert_eq!(status, 1, "{out}");
    assert!(
        out.ends_with(
            "2 positions asked for, 0 shown\n\
             not shown: loading: opening the table: no answer within 2 s\n\
             not shown: hanging: {\"op\":\"settle\"}: no answer within 2 s\n"
        ),
        "{out}"
    );
    assert!(!runs(loading) && !runs(hanging));
}

/// A socket beside this evidence, named by its whole path, could not be bound, and the stand-in
/// then refuses the hand-over as the game does.
#[test]
fn the_length_of_the_evidence_folders_path_or_of_a_name_stops_no_position() {
    let fixture = Fixture::new();
    let deep = ["d".repeat(200), "e".repeat(200)].join("/");
    let longest = "n".repeat(255);
    let mut given = position(&longest, &["pass"]);
    given["hand_over"] = json!("26july");
    let args = fixture.args(&[given], &fixture.path(&deep));
    let mut out = vec![];
    let status = execute(&args, Duration::from_secs(60), &mut out).expect("the list is sound");
    let out = String::from_utf8(out).unwrap();
    assert_eq!(status, 0, "{out}");
    assert!(out.contains("26july: Awaiting an agent"), "{out}");
    assert!(
        fixture
            .path(&deep)
            .join(longest)
            .join("table.png")
            .is_file()
    );
}

#[test]
fn a_list_that_cannot_run_as_written_is_refused_before_any_table_opens() {
    let fixture = Fixture::new();
    let long = "n".repeat(256);
    let sound = position("sound", &[]);
    for (positions, refusal) in [
        (vec![], "holds no position"),
        (vec![json!(["a"])], "line 1: a position is a JSON object"),
        (
            vec![json!({"seed": 5, "decisions": []})],
            "line 1: `name` is missing",
        ),
        (
            vec![json!({"name": "a", "decisions": []})],
            "line 1: `seed` is missing",
        ),
        (
            vec![json!({"name": "a", "seed": 5})],
            "line 1: `decisions` is missing",
        ),
        (
            vec![json!({"name": "a", "seed": -1, "decisions": []})],
            "line 1: `seed`",
        ),
        (
            vec![json!({"name": "a", "seed": 5, "decisions": "pass"})],
            "line 1: `decisions`",
        ),
        (
            vec![json!({"name": "a", "seed": 5, "decisions": [1]})],
            "line 1: `decisions`",
        ),
        (
            vec![json!({"name": "a", "seed": 5, "decisions": [], "press": []})],
            "line 1: unknown field `press`",
        ),
        (
            vec![sound.clone(), position("", &[])],
            "line 2: \"\" names no file",
        ),
        (vec![position("..", &[])], "line 1: \"..\" names no file"),
        (vec![position(".", &[])], "line 1: \".\" names no file"),
        (vec![position("a/b", &[])], "line 1: \"a/b\" names no file"),
        (
            vec![position("a\nb", &[])],
            "line 1: \"a\\nb\" names no file",
        ),
        (
            vec![position(&long, &[])],
            "is 256 bytes long, and a file name holds at most 255",
        ),
        (
            vec![sound.clone(), sound.clone()],
            "line 2: \"sound\" is named twice",
        ),
    ] {
        let refused = fixture.refusal(&positions);
        assert!(refused.contains(refusal), "{refused}\nwanted: {refusal}");
        assert!(!fixture.path("evidence").exists(), "{refusal}");
    }
}

#[test]
fn a_folder_with_files_a_missing_program_and_a_bad_size_are_refused() {
    let fixture = Fixture::new();
    let sound = [position("sound", &[])];
    let evidence = fixture.path("evidence");
    let args = fixture.args(&sound, &evidence);

    fs::create_dir(&evidence).unwrap();
    fs::write(evidence.join("notes.md"), "kept").unwrap();
    let refused = fixture.refusal_of(&args);
    assert!(refused.contains("already holds files"), "{refused}");
    assert_eq!(fs::read_dir(&evidence).unwrap().count(), 1);
    fs::remove_file(evidence.join("notes.md")).unwrap();

    let mut sized = args.clone();
    for bad in ["1920", "axb", "1920x", "1920x1080x3"] {
        sized[1] = bad.into();
        let refused = fixture.refusal_of(&sized);
        assert!(
            refused.contains("--seat-size needs WIDTHxHEIGHT"),
            "{refused}"
        );
    }

    fs::remove_file(fixture.path("programs/cuba-libre")).unwrap();
    let refused = fixture.refusal_of(&args);
    assert!(refused.contains("programs/cuba-libre"), "{refused}");
    assert_eq!(fs::read_dir(&evidence).unwrap().count(), 0);
}

#[test]
fn blank_lines_and_comments_of_a_list_are_no_positions() {
    let fixture = Fixture::new();
    let args = fixture.args(&[], &fixture.path("evidence"));
    let list = format!("# One position\n\n  {}\n", position("a", &[]));
    fs::write(fixture.path("positions.jsonl"), list).unwrap();
    let mut out = vec![];
    let status = execute(&args, Duration::from_secs(60), &mut out).expect("the list is sound");
    let out = String::from_utf8(out).unwrap();
    assert_eq!(status, 0);
    assert!(out.ends_with("\n1 position asked for, 1 shown\n"), "{out}");
}

#[test]
fn four_tables_at_most_run_at_once() {
    let fixture = Fixture::new();
    let names: Vec<String> = (0..9).map(|n| format!("p{n}")).collect();
    let positions: Vec<Value> = names
        .iter()
        .map(|name| position(name, &["fault:counted"]))
        .collect();
    let (status, out) = fixture.show(&positions);
    assert_eq!(status, 0, "{out}");
    let open = names.iter().map(|name| {
        let count = fixture.path("evidence").join(name).join("open");
        fs::read_to_string(count).unwrap().parse::<u32>().unwrap()
    });
    assert_eq!(open.max(), Some(4));
}

/// A table that stands for the owner's game, started beside the command.
struct OtherTable(Child);

impl OtherTable {
    fn start(fixture: &Fixture) -> Self {
        let save = fixture.path("owner");
        fs::create_dir(&save).unwrap();
        fs::write(save.join("save.json"), r#"["fault:never-opens"]"#).unwrap();
        let child = Command::new(fixture.path("programs").join("cuba-libre"))
            .args(["--agent-seat", "--player-socket", "elsewhere", "--save"])
            .arg(save.join("save.json"))
            .stdout(Stdio::null())
            .spawn()
            .expect("another table");
        Self(child)
    }
}

impl Drop for OtherTable {
    fn drop(&mut self) {
        self.0.kill().expect("its end");
        self.0.wait().expect("its end");
    }
}

/// `signal`, sent to the command while one table loads and one hangs: both end, and the table
/// that it did not start runs on. Gives the command's exit status and output.
fn stopped_by(signal: &str) -> (Option<i32>, String) {
    let fixture = Fixture::new();
    let other = OtherTable::start(&fixture);
    let command = fixture.start(&[
        position("loading", &["fault:never-opens"]),
        position("hanging", &["fault:hangs"]),
    ]);
    let tables = ["loading", "hanging"].map(|name| fixture.table_of(name));
    fixture.table_of("owner");
    let sent = Command::new("kill")
        .args([signal, &command.id().to_string()])
        .status();
    assert!(sent.expect("kill").success());
    let output = command.wait_with_output().expect("the command's end");
    for table in tables {
        assert!(ends(table), "table {table} runs on after {signal}");
    }
    assert!(
        runs(other.0.id()),
        "{signal} ended a table that the command did not start"
    );
    (
        output.status.code(),
        String::from_utf8(output.stdout).expect("UTF-8"),
    )
}

#[test]
fn an_interrupt_ends_the_commands_own_tables_and_says_so() {
    for signal in ["-INT", "-TERM"] {
        let (status, out) = stopped_by(signal);
        assert_eq!(status, Some(130), "{signal}");
        assert!(
            out.ends_with(
                "2 positions asked for, 0 shown\n\
                 not shown: loading: interrupted\n\
                 not shown: hanging: interrupted\n"
            ),
            "{out}"
        );
    }
}

#[test]
fn a_kill_ends_the_commands_own_tables() {
    let (status, _) = stopped_by("-KILL");
    assert_eq!(status, None);
}
