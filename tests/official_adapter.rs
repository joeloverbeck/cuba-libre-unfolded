//! Exercises the real Cuba Libre `Official` client adapter (`arrive_and_wait_for_call` and
//! `wake_when_idle`), `Terminals`, `Agents`, `Launch`, `run_again` (`launch` and `seat`),
//! `unfolded-tool-server`, `Host` and save at the running table, with isolated data
//! directories and local pure-Rust stand-ins for Claude Code and Codex (unfolded-tabletop#337).
//!
//! Without case-selection arguments this runs only the zero-`tmux` launch-profile check so CI
//! needs no `tmux`. Pass `fast`, `run`, or `case <name>` for the `tmux` adapter scenarios:
//!
//! ```sh
//! cargo test --locked --test official_adapter           # zero-tmux launch-profile check
//! cargo test --locked --test official_adapter -- fast   # profile check + non-timeout scenarios (~15 s)
//! cargo test --locked --test official_adapter -- run    # all scenarios in parallel (~4 min)
//! cargo test --locked --test official_adapter -- case <name>
//! ```
//!
//! This binary also runs as `<program> launch|seat ...` (via `agent_clients::run_again`) and
//! as symlinked `claude` / `codex` stand-ins on each scenario's isolated `PATH`.

#[path = "support/agent_table.rs"]
mod agent_table;

use agent_table::{AgentTable, send};
use cuba_libre_unfolded::{
    Faction::{self, Directorio, Government, M26, Syndicate},
    agent_clients::{
        self, Agents, Asked, Became, Client, Clients, GAME, Launch, News, Official, Rooms,
        Start as LaunchStart,
    },
    data_directory,
    faction_seats::{Player, SeatState},
    save::Session,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    ffi::OsString,
    fs::{self, OpenOptions},
    io::{self, BufRead, BufReader, Write},
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    process::{Command, ExitCode, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant, SystemTime},
};
use unfolded_client_launch::{Found, Launcher, Machine, Refusal};
use unfolded_client_terminals::Terminals;

const SEED: u64 = 5;
const HANDOFF: [&str; 5] = [
    "terror",
    "kidnap",
    "kidnap:roll",
    "terror:santiago:opposition",
    "terror:finish",
];
const SOON: Duration = Duration::from_secs(20);

type Case = (&'static str, fn());

/// Fast pure-Rust checks that need no `tmux` and run by default under `cargo test`.
const DEFAULT_CASES: &[Case] = &[(
    "previous_profile_claude_check_no_longer_admits_a_seat_while_codex_still_holds",
    previous_profile_claude_check_no_longer_admits_a_seat_while_codex_still_holds,
)];

const FAST_CASES: &[Case] = &[
    (
        "startup_quick_first_call_and_host_admission",
        startup_quick_first_call_and_host_admission,
    ),
    (
        "startup_cancellation_and_failed_initial_launch",
        startup_cancellation_and_failed_initial_launch,
    ),
    (
        "wake_cancelled_by_answer_before_typing",
        wake_cancelled_by_answer_before_typing,
    ),
    (
        "wake_becomes_idle_one_line_and_record_rules",
        wake_becomes_idle_one_line_and_record_rules,
    ),
    (
        "lost_window_start_fresh_and_take_back",
        lost_window_start_fresh_and_take_back,
    ),
];

const TIMEOUT_CASES: &[Case] = &[
    (
        "timeout_busy_wake_90s_allows_another_wake",
        timeout_busy_wake_90s_allows_another_wake,
    ),
    (
        "timeout_startup_not_ready_60s",
        timeout_startup_not_ready_60s,
    ),
    (
        "timeout_startup_silent_240s_clock_not_restarted",
        timeout_startup_silent_240s_clock_not_restarted,
    ),
    ("timeout_wake_silent_180s", timeout_wake_silent_180s),
];

fn all_cases() -> impl Iterator<Item = Case> {
    DEFAULT_CASES
        .iter()
        .chain(FAST_CASES)
        .chain(TIMEOUT_CASES)
        .copied()
}

/// Behaviour plan written by a test case for one stand-in window (`plan-<window>.json`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Plan {
    /// Exit immediately with this code before connecting to the tool server.
    exit_code: Option<i32>,
    /// Wait this long before sending `tools/list` and showing the prompt.
    delay_before_list_ms: u64,
    /// Omit `tools/list` (exercises `Missing::Tools`).
    skip_list: bool,
    /// Omit the client prompt (exercises `Missing::Prompt`).
    skip_prompt: bool,
    /// Send `tools/call("look")` right alongside `tools/list`, before waiting for any prompt.
    quick_call: bool,
    /// Show the busy indicator (`esc to interrupt`) instead of an idle prompt at start.
    start_busy: bool,
    /// Rewrite the `.seat` file's key to a wrong key before spawning the tool server so the
    /// tool call is recorded in `.jsonl` while `Host` refuses admission.
    wrong_seat_key: bool,
}

fn main() -> ExitCode {
    let raw: Vec<OsString> = std::env::args_os().collect();
    if let Some(name) = raw
        .first()
        .and_then(|arg| Path::new(arg).file_name())
        .and_then(|name| name.to_str())
        && matches!(name, "claude" | "codex")
    {
        return run_stand_in(name, &raw);
    }

    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(done) = agent_clients::run_again(&args) {
        return done.map_or_else(
            |why| {
                eprintln!("{why}");
                ExitCode::FAILURE
            },
            |()| ExitCode::SUCCESS,
        );
    }

    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["fast"] => {
            let cases: Vec<Case> = DEFAULT_CASES.iter().chain(FAST_CASES).copied().collect();
            run_suite(&cases)
        }
        ["run"] => {
            let cases: Vec<Case> = all_cases().collect();
            run_suite(&cases)
        }
        ["case", name] => run_in_isolated_env(name),
        ["exec-case", name] => {
            run_case(name);
            ExitCode::SUCCESS
        }
        ["fast" | "run" | "case" | "exec-case", ..] => {
            eprintln!("official_adapter: unexpected arguments {words:?}");
            ExitCode::FAILURE
        }
        _ => run_default_harness(&words),
    }
}

/// Handles default `cargo test` invocations (no `fast`/`run`/`case` subcommand): runs or
/// lists the zero-`tmux` `DEFAULT_CASES`, honoring `--list`, `--ignored`, `--exact`,
/// `--skip`, and positional filters so `scripts/check` and CI execute the pure-Rust profile
/// check without needing `tmux` and unrelated cargo-test filters skip cleanly.
fn run_default_harness(words: &[&str]) -> ExitCode {
    let mut list = false;
    let mut ignored = false;
    let mut exact = false;
    let mut filters = Vec::new();
    let mut skips = Vec::new();
    let mut next_is_skip = false;
    let mut skip_next = false;
    for &word in words {
        if next_is_skip {
            skips.push(word);
            next_is_skip = false;
            continue;
        }
        if skip_next {
            skip_next = false;
            continue;
        }
        match word {
            "--list" => list = true,
            "--ignored" => ignored = true,
            "--exact" => exact = true,
            "--skip" => next_is_skip = true,
            "--format" | "--color" | "--test-threads" | "--logfile" | "-Z" => {
                skip_next = true;
            }
            arg if arg.starts_with('-') => {}
            filter => filters.push(filter),
        }
    }
    let matches_word = |name: &str, word: &str| {
        if exact {
            name == word
        } else {
            name.contains(word)
        }
    };
    let chosen: Vec<Case> = if ignored {
        Vec::new()
    } else {
        DEFAULT_CASES
            .iter()
            .copied()
            .filter(|(name, _)| {
                (filters.is_empty() || filters.iter().any(|f| matches_word(name, f)))
                    && !skips.iter().any(|s| matches_word(name, s))
            })
            .collect()
    };
    if list {
        for (name, _) in chosen {
            println!("{name}: test");
        }
        return ExitCode::SUCCESS;
    }
    if chosen.is_empty() {
        return ExitCode::SUCCESS;
    }
    run_suite(&chosen)
}

/// Runs `cases` in parallel, each in its own isolated subprocess (`XDG_DATA_HOME`, `PATH`,
/// `TempDir`, and `tmux` server for the `tmux` scenarios).
fn run_suite(cases: &[Case]) -> ExitCode {
    let started = Instant::now();
    let results: Vec<(&str, Result<Duration, String>)> = thread::scope(|scope| {
        let handles: Vec<_> = cases
            .iter()
            .map(|&(name, _)| {
                scope.spawn(move || {
                    let begin = Instant::now();
                    let status = spawn_isolated(name);
                    (name, status.map(|()| begin.elapsed()))
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().unwrap())
            .collect()
    });
    let mut failed = 0;
    for (name, result) in &results {
        match result {
            Ok(elapsed) => println!("ok   {name} ({:.1}s)", elapsed.as_secs_f64()),
            Err(error) => {
                failed += 1;
                eprintln!("FAIL {name}\n{error}");
            }
        }
    }
    println!(
        "official_adapter: {} passed, {failed} failed ({:.1}s wall)",
        results.len() - failed,
        started.elapsed().as_secs_f64()
    );
    if failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn run_in_isolated_env(name: &str) -> ExitCode {
    if !all_cases().any(|(case, _)| case == name) {
        eprintln!("official_adapter: unknown case: {name}");
        return ExitCode::FAILURE;
    }
    match spawn_isolated(name) {
        Ok(()) => {
            println!("ok   {name}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("FAIL {name}\n{error}");
            ExitCode::FAILURE
        }
    }
}

fn spawn_isolated(name: &str) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let dir = tempfile::tempdir().map_err(|error| error.to_string())?;
    let xdg = dir.path().join("xdg");
    let programs = dir.path().join("programs");
    fs::create_dir_all(&xdg).map_err(|error| error.to_string())?;
    fs::create_dir_all(&programs).map_err(|error| error.to_string())?;
    for client in ["claude", "codex"] {
        symlink(&exe, programs.join(client)).map_err(|error| error.to_string())?;
    }
    let owners_path = std::env::var_os("PATH").unwrap_or_default();
    let path =
        std::env::join_paths(std::iter::once(programs).chain(std::env::split_paths(&owners_path)))
            .map_err(|error| error.to_string())?;
    let output = Command::new(&exe)
        .args(["exec-case", name])
        .env("XDG_DATA_HOME", &xdg)
        .env("PATH", &path)
        .output()
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("status: {}\n{stdout}{stderr}", output.status))
    }
}

fn run_case(name: &str) {
    let (_, run) = all_cases()
        .find(|(case, _)| *case == name)
        .unwrap_or_else(|| panic!("unknown case: {name}"));
    run();
}

// --- Stand-in `claude` / `codex` process (pure Rust, invoked via symlink) ----------------

fn run_stand_in(client_name: &str, raw: &[OsString]) -> ExitCode {
    let args: Vec<String> = raw
        .iter()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let client = Client::named(client_name).expect("known client");
    let pin = GAME.pin(client);

    match (client, words.as_slice()) {
        (Client::ClaudeCode, ["--version"]) => {
            println!("{} (Claude Code)", pin.version);
            return ExitCode::SUCCESS;
        }
        (Client::ClaudeCode, ["auth", "status"]) => {
            let home = std::env::var("CLAUDE_CONFIG_DIR").unwrap_or_default();
            println!(
                "{}",
                json!({
                    "loggedIn": true,
                    "authMethod": "claude.ai",
                    "apiProvider": "firstParty",
                    "subscriptionType": "max",
                    "configDirectory": home,
                })
            );
            return ExitCode::SUCCESS;
        }
        (Client::Codex, ["--version"]) => {
            println!("codex-cli {}", pin.version);
            return ExitCode::SUCCESS;
        }
        (Client::Codex, ["login", "status"]) => {
            println!("Logged in using ChatGPT");
            return ExitCode::SUCCESS;
        }
        (Client::Codex, ["debug", "models", "--bundled"]) => {
            println!("{}", json!({"models": [{"slug": pin.model}]}));
            return ExitCode::SUCCESS;
        }
        _ => {}
    }

    let exe_path = Path::new(&raw[0]);
    let programs = exe_path.parent().expect("programs dir");

    let cwd = std::env::current_dir().expect("cwd");
    let window = cwd
        .file_name()
        .expect("window folder")
        .to_string_lossy()
        .into_owned();
    let log = programs.join(format!("{window}.log"));
    let plan: Plan = read_plan(programs, &window);
    append_log(&log, &format!("started:{client_name}:args={args:?}"));

    if let Some(code) = plan.exit_code {
        append_log(&log, &format!("exit:{code}"));
        return ExitCode::from(u8::try_from(code).unwrap_or(1));
    }

    if plan.delay_before_list_ms > 0 {
        thread::sleep(Duration::from_millis(plan.delay_before_list_ms));
    }

    if plan.wrong_seat_key {
        let seat_file = cwd.with_extension("seat");
        let mut seat: Value =
            serde_json::from_str(&fs::read_to_string(&seat_file).expect("read seat"))
                .expect("parse seat");
        seat["key"] = json!("00000000000000000000000000000000");
        fs::write(&seat_file, seat.to_string()).expect("write tampered seat");
    }

    let mut mcp = spawn_mcp_server(client, &cwd, &window);
    let (reply_tx, reply_rx) = mpsc::channel::<Value>();
    let mcp_stdout = mcp.stdout.take().expect("mcp stdout");
    let reply_log = log.clone();
    thread::spawn(move || {
        for line in BufReader::new(mcp_stdout).lines().map_while(Result::ok) {
            if let Ok(value) = serde_json::from_str::<Value>(&line) {
                append_log(&reply_log, &format!("mcp_reply:{value}"));
                let _ = reply_tx.send(value);
            }
        }
    });

    let mut mcp_stdin = mcp.stdin.take().expect("mcp stdin");
    let mut next_id = 1_u64;

    let init_id = send_rpc(
        &mut mcp_stdin,
        &mut next_id,
        "initialize",
        Some(json!({
            "protocolVersion": "2025-11-25",
            "capabilities": {},
            "clientInfo": {"name": "official-adapter-stand-in", "version": "1"},
        })),
    );
    wait_reply(&reply_rx, init_id);
    writeln!(
        mcp_stdin,
        "{}",
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"})
    )
    .expect("write initialized");
    mcp_stdin.flush().expect("flush initialized");

    let prompt = match client {
        Client::ClaudeCode => "❯",
        Client::Codex => "›",
    };

    if !plan.skip_list {
        let list_id = send_rpc(&mut mcp_stdin, &mut next_id, "tools/list", None);
        if plan.quick_call {
            // Send tools/call right alongside tools/list before reading the list reply.
            let call_id = send_rpc(
                &mut mcp_stdin,
                &mut next_id,
                "tools/call",
                Some(json!({"name": "look", "arguments": {}})),
            );
            wait_reply(&reply_rx, list_id);
            append_log(&log, "listed");
            let reply = wait_reply(&reply_rx, call_id);
            append_log(&log, &format!("quick_look:{reply}"));
        } else {
            wait_reply(&reply_rx, list_id);
            append_log(&log, "listed");
        }
    }

    if !plan.skip_prompt {
        if plan.start_busy {
            print!("\x1b[2J\x1b[H{prompt} esc to interrupt");
            append_log(&log, "busy");
        } else {
            print!("\x1b[2J\x1b[H{prompt} ");
            append_log(&log, "idle");
        }
        let _ = io::stdout().flush();
    }

    let typed_log = log.clone();
    thread::spawn(move || {
        for line in io::stdin().lock().lines().map_while(Result::ok) {
            append_log(&typed_log, &format!("typed:{line}"));
        }
    });

    loop {
        if take_signal(programs, &window, "go_idle").is_some() {
            print!("\x1b[2J\x1b[H{prompt} ");
            let _ = io::stdout().flush();
            append_log(&log, "idle");
        }
        if take_signal(programs, &window, "call_look").is_some() {
            let id = send_rpc(
                &mut mcp_stdin,
                &mut next_id,
                "tools/call",
                Some(json!({"name": "look", "arguments": {}})),
            );
            append_log(&log, &format!("called:look:{id}"));
        }
        if let Some(payload) = take_signal(programs, &window, "call_choose") {
            let args: Value = serde_json::from_str(&payload).expect("choose json");
            let id = send_rpc(
                &mut mcp_stdin,
                &mut next_id,
                "tools/call",
                Some(json!({"name": "choose", "arguments": args})),
            );
            append_log(&log, &format!("called:choose:{id}"));
        }
        if take_signal(programs, &window, "exit").is_some() {
            append_log(&log, "exiting");
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    drop(mcp_stdin);
    let _ = mcp.wait();
    ExitCode::SUCCESS
}

fn send_rpc(stdin: &mut impl Write, next_id: &mut u64, method: &str, params: Option<Value>) -> u64 {
    let id = *next_id;
    *next_id += 1;
    let msg = match params {
        Some(params) => json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}),
        None => json!({"jsonrpc": "2.0", "id": id, "method": method}),
    };
    writeln!(stdin, "{msg}").expect("write mcp stdin");
    stdin.flush().expect("flush mcp stdin");
    id
}

fn read_plan(programs: &Path, window: &str) -> Plan {
    let path = programs.join(format!("plan-{window}.json"));
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn append_log(path: &Path, line: &str) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("open log");
    writeln!(file, "{line}").expect("write log");
    file.flush().expect("flush log");
}

fn take_signal(programs: &Path, window: &str, kind: &str) -> Option<String> {
    let path = programs.join(format!("sig-{window}.{kind}"));
    let content = fs::read_to_string(&path).ok()?;
    let _ = fs::remove_file(&path);
    Some(content)
}

fn wait_reply(rx: &mpsc::Receiver<Value>, id: u64) -> Value {
    let deadline = Instant::now() + SOON;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        let msg = rx
            .recv_timeout(remaining)
            .unwrap_or_else(|_| panic!("timed out waiting for MCP reply id {id}"));
        if msg["id"].as_u64() == Some(id) {
            return msg;
        }
    }
}

fn spawn_mcp_server(client: Client, cwd: &Path, window: &str) -> std::process::Child {
    let (command, args, admission) = match client {
        Client::ClaudeCode => {
            let text = fs::read_to_string(cwd.join("mcp.json")).expect("read mcp.json");
            let json: Value = serde_json::from_str(&text).expect("parse mcp.json");
            let server = &json["mcpServers"][GAME.server];
            let command = server["command"].as_str().expect("command").to_owned();
            let args: Vec<String> = serde_json::from_value(server["args"].clone()).expect("args");
            let admission = server["env"][GAME.admission]
                .as_str()
                .expect("admission")
                .to_owned();
            (command, args, admission)
        }
        Client::Codex => {
            let home = PathBuf::from(std::env::var_os("CODEX_HOME").expect("CODEX_HOME"));
            let text = fs::read_to_string(home.join(format!("{window}.config.toml")))
                .expect("read codex profile");
            parse_codex_mcp(&text)
        }
    };
    Command::new(command)
        .args(args)
        .env(GAME.admission, admission)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn tool server")
}

fn parse_codex_mcp(toml: &str) -> (String, Vec<String>, String) {
    let section = toml
        .split_once(&format!("[mcp_servers.{}]", GAME.server))
        .expect("mcp_servers section")
        .1;
    let mut command = None;
    let mut args = None;
    let mut admission = None;
    let env_prefix = format!("env = {{ {} = ", GAME.admission);
    for line in section.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("command = ") {
            command = Some(serde_json::from_str::<String>(rest).expect("command string"));
        } else if let Some(rest) = line.strip_prefix("args = ") {
            args = Some(serde_json::from_str::<Vec<String>>(rest).expect("args list"));
        } else if let Some(rest) = line.strip_prefix(&env_prefix) {
            let value = rest.strip_suffix(" }").expect("env closing brace");
            admission = Some(serde_json::from_str::<String>(value).expect("admission string"));
        }
    }
    (
        command.expect("command"),
        args.expect("args"),
        admission.expect("admission"),
    )
}

// --- Test harness for one isolated scenario ----------------------------------------------

struct Harness {
    rooms: Rooms,
    programs: PathBuf,
    table: AgentTable,
    agents: Agents,
    program: PathBuf,
}

impl Harness {
    fn open(prepare_clients: &[Client]) -> Self {
        let data = data_directory::here().expect("isolated XDG_DATA_HOME");
        let programs = std::env::split_paths(&std::env::var_os("PATH").expect("PATH"))
            .next()
            .expect("programs dir on PATH");
        let saves = data.join("saves");
        fs::create_dir_all(&saves).unwrap();
        let save = saves.join("match.json");
        let mut session = Session::create_seeded(&save, SEED).unwrap();
        for action in HANDOFF {
            play(&mut session, action);
        }
        let rooms = Rooms {
            data: data.clone(),
            save: save.clone(),
        };
        let launcher = Launcher {
            game: GAME,
            machine: Machine::this(&data),
        };
        let now = SystemTime::now();
        for &client in prepare_clients {
            launcher.confirm_no_charges(client, now).unwrap();
            launcher.record_check(client, now).unwrap();
            let ready = launcher.readiness(client);
            assert!(ready.ready(), "{client:?} not ready: {:?}", ready.refused);
        }
        let program = std::env::current_exe().unwrap();
        let table = AgentTable::open(&rooms, session);
        let agents = Agents::official(rooms.clone(), program.clone());
        Self {
            rooms,
            programs,
            table,
            agents,
            program,
        }
    }

    fn set_plan(&self, window: &str, plan: &Plan) {
        let path = self.programs.join(format!("plan-{window}.json"));
        fs::write(path, serde_json::to_string(plan).unwrap()).unwrap();
    }

    fn signal(&self, window: &str, kind: &str, content: &str) {
        let path = self.programs.join(format!("sig-{window}.{kind}"));
        fs::write(path, content).unwrap();
    }

    fn log(&self, window: &str) -> String {
        fs::read_to_string(self.programs.join(format!("{window}.log"))).unwrap_or_default()
    }

    fn typed_lines(&self, window: &str) -> Vec<String> {
        self.log(window)
            .lines()
            .filter_map(|line| line.strip_prefix("typed:").map(str::to_owned))
            .collect()
    }

    fn mcp_replies(&self, window: &str) -> Vec<Value> {
        self.log(window)
            .lines()
            .filter_map(|line| line.strip_prefix("mcp_reply:"))
            .filter_map(|json| serde_json::from_str::<Value>(json).ok())
            .collect()
    }

    fn mcp_reply(&self, window: &str, id: u64) -> Value {
        let end = Instant::now() + SOON;
        loop {
            if let Some(reply) = self
                .mcp_replies(window)
                .into_iter()
                .find(|msg| msg["id"] == id)
            {
                return reply;
            }
            assert!(
                Instant::now() < end,
                "{window} never logged MCP reply id {id}:\n{}",
                self.log(window)
            );
            thread::sleep(Duration::from_millis(25));
        }
    }

    fn assert_look_privacy(&self, faction: Faction, key: &str, reply: &Value, expect_yours: bool) {
        assert_eq!(reply["result"]["isError"], json!(false), "{reply}");
        let text = reply["result"]["content"][0]["text"]
            .as_str()
            .expect("look text");
        let look: Value = serde_json::from_str(text).expect("look json");
        assert_eq!(look["brief"]["faction"], json!(faction), "{look}");
        assert_eq!(look["view"]["faction"], json!(faction), "{look}");
        assert_eq!(
            look["view"]["decision"]["yours"],
            json!(expect_yours),
            "{look}"
        );
        let record = self
            .table
            .human(|_, room| serde_json::to_value(room.session.game()).unwrap());
        let random = record["random"].to_string();
        let socket_text = self.rooms.socket().display().to_string();
        for (what, secret) in [
            ("random state", random.as_str()),
            ("launch key", key),
            ("socket path", socket_text.as_str()),
            ("draw_deck", "\"draw_deck\""),
            ("seed", "\"seed\""),
        ] {
            assert!(!text.contains(secret), "{faction:?} leaked {what}");
        }
    }

    fn wait_log(&self, window: &str, needle: &str, patience: Duration) {
        let end = Instant::now() + patience;
        while !self.log(window).contains(needle) {
            assert!(
                Instant::now() < end,
                "{window} never logged {needle:?}:\n{}",
                self.log(window)
            );
            thread::sleep(Duration::from_millis(25));
        }
    }

    fn hand_over(&mut self, faction: Faction, client: Client) -> String {
        let key = self
            .agents
            .start(faction, client, Instant::now(), || {})
            .unwrap();
        let launch_key = key.clone();
        self.table
            .human(move |host, _| host.launch(faction, &launch_key));
        key
    }

    fn wait_news(&mut self, patience: Duration) -> Vec<News> {
        let end = Instant::now() + patience;
        while !self.agents.has_news() {
            assert!(Instant::now() < end, "timed out waiting for agent news");
            thread::sleep(Duration::from_millis(25));
        }
        self.agents.news()
    }

    fn sessions_dir(&self) -> PathBuf {
        self.rooms.socket().parent().unwrap().to_owned()
    }

    fn decisions(&self) -> Vec<String> {
        let bytes = fs::read(&self.rooms.save).unwrap();
        let record: Value = serde_json::from_slice(&bytes).unwrap();
        serde_json::from_value(record["payload"]["decisions"].clone()).unwrap()
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        for faction in Faction::ALL {
            self.agents.give_up(faction);
        }
        Terminals::of(&self.rooms.save).end();
    }
}

fn play(session: &mut Session, action: &str) {
    let seen = session.observe();
    let choice = seen
        .choices
        .iter()
        .find(|choice| choice.action() == action)
        .unwrap_or_else(|| panic!("{action} not offered at {}", seen.revision));
    session
        .submit(choice.owner, seen.revision, &choice.id)
        .unwrap();
}

// --- Zero-tmux launch-profile check (runs by default under `cargo test`) ----------------

/// unfolded-tabletop#337: with isolated records, a client check recorded for the previous
/// (`52bce68`) launch profile no longer admits Claude Code (while preserving its sign-in and
/// charge confirmation), whereas a valid `52bce68` Codex pass still holds.
fn previous_profile_claude_check_no_longer_admits_a_seat_while_codex_still_holds() {
    // Literal launch-profile fingerprints of Cuba Libre `b9a7a3c7` at `unfolded-tabletop`
    // `52bce6828273b813d4150e1e95937f799d84f683`.
    const PREVIOUS_CLAUDE: &str =
        "f91f07960ff564ed5579bfe0e3f8733bec567ec26e9b05d590f3ca52b5010181";
    const PREVIOUS_CODEX: &str = "4aaaf9144240f6dfece5242497f2b7c17cae9af9f5cda4ddddc79e584a473758";

    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let root = dir.path().join("root");
    fs::create_dir_all(&root).unwrap();

    // `spawn_isolated` puts pure-Rust `claude`/`codex` symlinks to `current_exe()` first on `PATH`.
    let path = std::env::var_os("PATH").expect("isolated PATH with stand-in clients");
    let machine = Machine {
        env: vec![("PATH".into(), path)],
        root,
        data: data.clone(),
    };
    let launcher = Launcher {
        game: GAME,
        machine,
    };
    for (client, fingerprint) in [
        (Client::ClaudeCode, PREVIOUS_CLAUDE),
        (Client::Codex, PREVIOUS_CODEX),
    ] {
        let version = GAME.pin(client).version;
        let home = launcher.machine.home(client);
        fs::create_dir_all(&home).unwrap();
        fs::write(
            home.join("no-extra-usage.json"),
            json!({"version": version, "seconds": 1_798_000_000_u64}).to_string(),
        )
        .unwrap();
        fs::write(
            home.join("client-check.json"),
            json!({
                "version": version,
                "fingerprint": fingerprint,
                "seconds": 1_798_000_000_u64,
            })
            .to_string(),
        )
        .unwrap();
    }

    let claude = launcher.readiness(Client::ClaudeCode);
    assert!(!claude.ready(), "{claude:?}");
    assert!(
        matches!(claude.refused[..], [Refusal::CheckedWithOtherProfile]),
        "{:?}",
        claude.refused
    );
    assert!(claude.found.contains(&Found::Version), "{claude:?}");
    assert!(
        claude.found.contains(&Found::SignedIn {
            plan: Some("max".into()),
        }),
        "{claude:?}"
    );
    assert!(
        claude.found.contains(&Found::NoFurtherCharges),
        "{claude:?}"
    );
    let rooms = Rooms {
        data,
        save: dir.path().join("match.json"),
    };
    let launch = Launch::new(&rooms, Directorio, Client::ClaudeCode).unwrap();
    let seat = launch.seat(Path::new("/bin/false"));
    let refused = launcher
        .start(Client::ClaudeCode, &seat, LaunchStart::Fresh)
        .unwrap_err();
    assert!(
        matches!(refused.refused[..], [Refusal::CheckedWithOtherProfile]),
        "{:?}",
        refused.refused
    );
    assert!(!launch.folder.exists());

    let profile = GAME.profile(Client::ClaudeCode).unwrap();
    assert!(
        profile.text.contains("\"syncClaudeAiPlugins\": false")
            && profile.text.contains("\"syncClaudeAiSkills\": false"),
        "{}",
        profile.text
    );

    let codex = launcher.readiness(Client::Codex);
    assert!(codex.ready(), "{codex:?}");
    assert!(codex.refused.is_empty(), "{codex:?}");
    assert!(codex.found.contains(&Found::Version), "{codex:?}");
    assert!(
        codex.found.contains(&Found::SignedIn { plan: None }),
        "{codex:?}"
    );
    assert!(codex.found.contains(&Found::NoFurtherCharges), "{codex:?}");
    assert!(codex.found.contains(&Found::Checked), "{codex:?}");
}

// --- Fast scenarios ----------------------------------------------------------------------

/// Quick first call alongside `tools/list` on both Codex (untyped) and Claude Code (typed),
/// plus host-only faction admission.
fn startup_quick_first_call_and_host_admission() {
    let mut h = Harness::open(&[Client::Codex, Client::ClaudeCode]);
    h.set_plan(
        "directorio-1",
        &Plan {
            quick_call: true,
            ..Plan::default()
        },
    );
    h.set_plan(
        "26july-1",
        &Plan {
            quick_call: true,
            ..Plan::default()
        },
    );
    h.set_plan(
        "syndicate-1",
        &Plan {
            quick_call: true,
            wrong_seat_key: true,
            ..Plan::default()
        },
    );

    // Fresh Codex: untyped start, tools/call sent alongside tools/list.
    let dir_key = h.hand_over(Directorio, Client::Codex);
    let news = h.wait_news(SOON);
    assert_eq!(
        news,
        [News {
            faction: Directorio,
            asked: Asked::HandOver,
            became: Became::Called,
        }]
    );
    h.wait_log("directorio-1", "quick_look:", SOON);
    assert!(
        h.typed_lines("directorio-1").is_empty(),
        "fresh Codex should receive no typed line: {:?}",
        h.typed_lines("directorio-1")
    );
    assert_eq!(
        h.table.human(|host, _| host.player(Directorio)),
        Player::Agent
    );
    let dir_reply = h.mcp_reply("directorio-1", 3);
    h.assert_look_privacy(Directorio, &dir_key, &dir_reply, true);

    // Fresh Claude Code: typed opening line once up, early call counted once up.
    let m26_key = h.hand_over(M26, Client::ClaudeCode);
    let news = h.wait_news(SOON);
    assert_eq!(
        news,
        [News {
            faction: M26,
            asked: Asked::HandOver,
            became: Became::Called,
        }]
    );
    h.wait_log("26july-1", "typed:", SOON);
    assert_eq!(h.typed_lines("26july-1"), [GAME.opening]);
    assert_eq!(h.table.human(|host, _| host.player(M26)), Player::Agent);
    let m26_reply = h.mcp_reply("26july-1", 3);
    h.assert_look_privacy(M26, &m26_key, &m26_reply, false);

    // Host-only admission: a call recorded in `.jsonl` shows contact to `Official`, yet
    // `Host` refuses the wrong launch key and never admits Syndicate to `Player::Agent`.
    h.hand_over(Syndicate, Client::Codex);
    assert_eq!(
        h.wait_news(SOON),
        [News {
            faction: Syndicate,
            asked: Asked::HandOver,
            became: Became::Called,
        }]
    );
    h.wait_log("syndicate-1", "quick_look:", SOON);
    assert_eq!(
        h.table.human(|host, _| host.player(Syndicate)),
        Player::Nobody,
        "only Host admits an agent to a faction"
    );
    assert_eq!(
        h.table
            .human(|host, room| host.state(Syndicate, room.session.game(), Instant::now())),
        SeatState::Starting
    );
    let syn_reply = h.mcp_reply("syndicate-1", 3);
    assert_eq!(syn_reply["result"]["isError"], json!(true), "{syn_reply}");
    h.agents.give_up(Syndicate);
    h.table.human(|host, _| send(host.take_back(Syndicate)));
    assert_eq!(
        h.table.human(|host, _| host.player(Syndicate)),
        Player::Human
    );
}

/// Startup cancellation discards results without typing; on failed initial handover
/// (unready or early exit), `Official` + `Agents` emit
/// `News { asked: Asked::HandOver, became: Became::Failed(why) }` (`!why.client_runs`)
/// with preserved failure messages for `FactionSeats::hear` (`src/tabletop/faction_seats.rs`,
/// covered by its unit tests), and `Host::take_back` leaves the faction `Player::Human`.
fn startup_cancellation_and_failed_initial_launch() {
    let mut h = Harness::open(&[Client::Codex]);
    let before = h.decisions();

    // 1. Unready client (Claude Code has no check/confirmation recorded): `Official` + `Agents`
    //    emit `Asked::HandOver` + `Became::Failed` (`!client_runs`) with the preserved failure
    //    message for `FactionSeats::hear`; `Host::take_back` leaves the faction `Player::Human`.
    h.hand_over(Directorio, Client::ClaudeCode);
    let news = h.wait_news(SOON);
    assert_eq!(news.len(), 1);
    assert_eq!(
        (news[0].faction, news[0].asked),
        (Directorio, Asked::HandOver)
    );
    let Became::Failed(ref why) = news[0].became else {
        panic!("expected Failed, got {:?}", news[0].became);
    };
    assert!(!why.client_runs, "{why}");
    assert!(
        why.why
            .contains("have not confirmed for this version of Claude Code"),
        "{why}"
    );
    h.agents.give_up(Directorio);
    h.table.human(|host, _| send(host.take_back(Directorio)));
    assert_eq!(
        h.table.human(|host, _| host.player(Directorio)),
        Player::Human
    );
    assert_eq!(h.decisions(), before);

    // 2. Client exits immediately before calling (`Heard::Ended`): `Official` + `Agents` emit
    //    `Asked::HandOver` + `Became::Failed` (`!client_runs`) with the preserved failure
    //    message for `FactionSeats::hear`; `Host::take_back` leaves the faction `Player::Human`.
    h.set_plan(
        "directorio-2",
        &Plan {
            exit_code: Some(3),
            ..Plan::default()
        },
    );
    h.hand_over(Directorio, Client::Codex);
    let news = h.wait_news(SOON);
    assert_eq!(news.len(), 1);
    assert_eq!(
        (news[0].faction, news[0].asked),
        (Directorio, Asked::HandOver)
    );
    let Became::Failed(ref why) = news[0].became else {
        panic!("expected Failed on exit, got {:?}", news[0].became);
    };
    assert!(!why.client_runs, "{why}");
    assert_eq!(
        why.why,
        "Codex started, and ended before its agent sat down."
    );
    h.agents.give_up(Directorio);
    h.table.human(|host, _| send(host.take_back(Directorio)));
    assert_eq!(
        h.table.human(|host, _| host.player(Directorio)),
        Player::Human
    );

    // 3. Cancellation during startup: Claude Code connects (tools/list), pauses before prompt,
    //    and human takes the faction back -> cancelled news discarded, nothing typed, window closes.
    let launcher = Launcher {
        game: GAME,
        machine: Machine::this(&h.rooms.data),
    };
    let now = SystemTime::now();
    launcher
        .confirm_no_charges(Client::ClaudeCode, now)
        .unwrap();
    launcher.record_check(Client::ClaudeCode, now).unwrap();
    h.set_plan(
        "directorio-3",
        &Plan {
            skip_prompt: true,
            ..Plan::default()
        },
    );
    h.hand_over(Directorio, Client::ClaudeCode);
    h.wait_log("directorio-3", "listed", SOON);
    h.agents.give_up(Directorio);
    h.table.human(|host, _| send(host.take_back(Directorio)));
    let terminals = Terminals::of(&h.rooms.save);
    let end = Instant::now() + SOON;
    while terminals.is_open("directorio-3") {
        assert!(Instant::now() < end, "cancelled window stayed open");
        thread::sleep(Duration::from_millis(50));
    }
    // `Agents::has_news` turns true once the cancelled worker posts to the mailbox;
    // `Agents::news` then drops the `given_up` entry.
    assert_eq!(
        h.wait_news(SOON),
        [],
        "cancelled startup must reach the mailbox and be discarded"
    );
    assert!(
        h.typed_lines("directorio-3").is_empty(),
        "cancelled startup must not type opening line"
    );
    assert_eq!(
        h.table.human(|host, _| host.player(Directorio)),
        Player::Human
    );
    assert_eq!(h.decisions(), before);
}

/// Answer arriving during Wake cancels before typing -> choice commits once and client
/// receives no reminder.
fn wake_cancelled_by_answer_before_typing() {
    let mut h = Harness::open(&[Client::ClaudeCode]);
    h.set_plan(
        "directorio-1",
        &Plan {
            quick_call: true,
            start_busy: true,
            ..Plan::default()
        },
    );
    h.hand_over(Directorio, Client::ClaudeCode);
    assert_eq!(
        h.wait_news(SOON),
        [News {
            faction: Directorio,
            asked: Asked::HandOver,
            became: Became::Called,
        }]
    );
    h.wait_log("directorio-1", "typed:", SOON);
    assert_eq!(h.typed_lines("directorio-1"), [GAME.opening]);

    // Client is busy (`esc to interrupt`), so Wake waits in `wake_when_idle`.
    h.agents.wake(Directorio, Instant::now(), || {}).unwrap();
    assert!(h.agents.waking(Directorio));
    thread::sleep(Duration::from_millis(400));

    // Answer arrives during the Wake wait -> commits once -> host hears it -> Wake cancels.
    h.signal(
        "directorio-1",
        "call_choose",
        &json!({"revision": 5, "id": "5:directorio:pass"}).to_string(),
    );
    assert!(h.table.comes(SOON, |_, room| room.commits.len() == 1));
    h.agents.heard(Directorio);
    assert!(!h.agents.waking(Directorio));
    assert!(!h.agents.woken(Directorio));

    // Even once the client becomes idle, no returning line is typed and the cancelled
    // Wake worker's mailbox entry is discarded.
    h.signal("directorio-1", "go_idle", "");
    h.wait_log("directorio-1", "idle", SOON);
    thread::sleep(Duration::from_secs(3));
    assert_eq!(h.typed_lines("directorio-1"), [GAME.opening]);
    assert_eq!(
        h.wait_news(SOON),
        [],
        "cancelled wake must reach the mailbox and be discarded"
    );
    let commits = h.table.human(|_, room| room.commits.clone());
    assert_eq!(commits, [(Directorio, "5:directorio:pass".to_owned())]);
    assert_eq!(h.table.human(|_, room| room.session.observe().revision), 6);
}

/// Client starts busy, becomes idle -> receives ONE returning line, waits separately for a
/// new call (typing alone and earlier requests never establish recovery), and an unreadable
/// existing record end credits no requests even after becoming readable (unfolded-tabletop#324).
fn wake_becomes_idle_one_line_and_record_rules() {
    let mut h = Harness::open(&[Client::ClaudeCode, Client::Codex]);
    h.set_plan(
        "directorio-1",
        &Plan {
            quick_call: true,
            start_busy: true,
            ..Plan::default()
        },
    );
    h.hand_over(Directorio, Client::ClaudeCode);
    assert_eq!(
        h.wait_news(SOON),
        [News {
            faction: Directorio,
            asked: Asked::HandOver,
            became: Became::Called,
        }]
    );
    h.wait_log("directorio-1", "typed:", SOON);
    assert_eq!(h.typed_lines("directorio-1"), [GAME.opening]);

    // Wake while busy -> becomes idle -> receives ONE returning line.
    h.agents.wake(Directorio, Instant::now(), || {}).unwrap();
    thread::sleep(Duration::from_millis(800));
    assert_eq!(
        h.typed_lines("directorio-1"),
        [GAME.opening],
        "busy client receives nothing yet"
    );
    h.signal("directorio-1", "go_idle", "");
    h.wait_log("directorio-1", GAME.returning, SOON);
    assert_eq!(
        h.typed_lines("directorio-1"),
        [GAME.opening, GAME.returning]
    );

    // Typing alone does not recover, and the earlier `look` in `.jsonl` does not count.
    thread::sleep(Duration::from_secs(3));
    assert!(
        !h.agents.has_news() && h.agents.waking(Directorio),
        "typing alone or earlier requests must not satisfy Wake"
    );

    // A new tool call establishes recovery.
    h.signal("directorio-1", "call_look", "");
    assert_eq!(
        h.wait_news(SOON),
        [News {
            faction: Directorio,
            asked: Asked::Wake,
            became: Became::Called,
        }]
    );
    assert_eq!(
        h.typed_lines("directorio-1"),
        [GAME.opening, GAME.returning],
        "Wake sends at most one returning line"
    );

    // Unreadable existing record end at Wake (unfolded-tabletop#324): credits no requests
    // even if the record later becomes readable with a fresh call.
    h.set_plan(
        "syndicate-1",
        &Plan {
            quick_call: true,
            ..Plan::default()
        },
    );
    h.hand_over(Syndicate, Client::Codex);
    assert_eq!(
        h.wait_news(SOON),
        [News {
            faction: Syndicate,
            asked: Asked::HandOver,
            became: Became::Called,
        }]
    );
    let record = h.sessions_dir().join("syndicate-1.jsonl");
    let saved_record = fs::read_to_string(&record).unwrap();
    fs::remove_file(&record).unwrap();
    fs::create_dir(&record).unwrap();
    assert!(
        fs::metadata(&record).expect("stat dir").len() > 0,
        "directory record must have non-zero size so requests_from_now reads and fails"
    );

    let stopped = Arc::new(AtomicBool::new(false));
    let wake_stopped = Arc::clone(&stopped);
    let wake_rooms = h.rooms.clone();
    let wake_program = h.program.clone();
    let wake_launch: Launch = serde_json::from_str(
        &fs::read_to_string(h.sessions_dir().join("syndicate-1.seat")).unwrap(),
    )
    .unwrap();
    let wake_done = Arc::new(AtomicBool::new(false));
    let wake_done_flag = Arc::clone(&wake_done);
    let wake_thread = thread::spawn(move || {
        let official = Official::new(&wake_rooms.data, wake_program);
        let became = official.wake(&wake_launch, &|| wake_stopped.load(Ordering::SeqCst));
        wake_done_flag.store(true, Ordering::SeqCst);
        became
    });

    h.wait_log("syndicate-1", GAME.returning, SOON);
    // Replace the unreadable directory with a readable record containing both old and new calls.
    fs::remove_dir(&record).unwrap();
    let mut revived = saved_record;
    revived.push_str(
        "{\"received\":{\"jsonrpc\":\"2.0\",\"id\":99,\"method\":\"tools/call\",\"params\":{\"name\":\"look\"}}}\n",
    );
    fs::write(&record, revived).unwrap();
    thread::sleep(Duration::from_secs(2));
    assert!(
        !wake_done.load(Ordering::SeqCst),
        "unreadable existing record end must credit no requests even once readable"
    );
    stopped.store(true, Ordering::SeqCst);
    assert_eq!(wake_thread.join().unwrap(), Became::Called);
}

/// Lost window (`NotWoken::Gone`), `Start fresh`, and `Take back`: pending choice stays open,
/// only the intended faction changes hands, replaced sessions' real previously-joined
/// identities are refused, seat privacy holds, and the host commits the choice once.
fn lost_window_start_fresh_and_take_back() {
    let mut h = Harness::open(&[Client::ClaudeCode, Client::Codex]);
    h.set_plan(
        "directorio-2",
        &Plan {
            exit_code: Some(3),
            ..Plan::default()
        },
    );
    for window in [
        "directorio-1",
        "syndicate-1",
        "directorio-3",
        "directorio-4",
    ] {
        h.set_plan(
            window,
            &Plan {
                quick_call: true,
                ..Plan::default()
            },
        );
    }

    let dir_key1 = h.hand_over(Directorio, Client::ClaudeCode);
    assert_eq!(
        h.wait_news(SOON),
        [News {
            faction: Directorio,
            asked: Asked::HandOver,
            became: Became::Called,
        }]
    );
    let syn_key = h.hand_over(Syndicate, Client::Codex);
    assert_eq!(
        h.wait_news(SOON),
        [News {
            faction: Syndicate,
            asked: Asked::HandOver,
            became: Became::Called,
        }]
    );
    assert_eq!(
        h.table.human(|host, _| host.players()),
        [Player::Human, Player::Human, Player::Agent, Player::Agent]
    );
    let dir_reply = h.mcp_reply("directorio-1", 3);
    h.assert_look_privacy(Directorio, &dir_key1, &dir_reply, true);
    let syn_reply = h.mcp_reply("syndicate-1", 3);
    h.assert_look_privacy(Syndicate, &syn_key, &syn_reply, false);

    // 1. Lost window -> `Official` + `Agents` emit `Asked::Wake` + `Became::Failed`
    //    (`!client_runs`, `NotWoken::Gone`) for `FactionSeats::hear`; `Host::dismiss` leaves
    //    Directorio `Player::Nobody` / `SeatState::Gone` with its choice open, Syndicate untouched.
    h.signal("directorio-1", "exit", "");
    let terminals = Terminals::of(&h.rooms.save);
    let end = Instant::now() + SOON;
    while terminals.is_open("directorio-1") {
        assert!(Instant::now() < end, "directorio-1 did not exit");
        thread::sleep(Duration::from_millis(25));
    }
    h.agents.wake(Directorio, Instant::now(), || {}).unwrap();
    let news = h.wait_news(SOON);
    assert_eq!(news.len(), 1);
    assert_eq!((news[0].faction, news[0].asked), (Directorio, Asked::Wake));
    let Became::Failed(ref why) = news[0].became else {
        panic!("expected Failed for lost window, got {:?}", news[0].became);
    };
    assert!(
        !why.client_runs && why.why == "Claude Code has ended.",
        "{why}"
    );
    h.table.human(|host, _| send(host.dismiss(Directorio)));
    assert_eq!(
        h.table.human(|host, _| host.players()),
        [Player::Human, Player::Human, Player::Nobody, Player::Agent]
    );
    assert_eq!(
        h.table
            .human(|host, room| host.state(Directorio, room.session.game(), Instant::now())),
        SeatState::Gone
    );
    assert_eq!(h.table.human(|_, room| room.session.observe().revision), 5);
    assert!(h.table.human(|_, room| room.commits.is_empty()));

    // 2. Failed Start fresh (`directorio-2` exits before calling): `Official` + `Agents` emit
    //    `Asked::StartFresh` + `Became::Failed` (`!client_runs`) with the preserved message for
    //    `FactionSeats::hear` (`src/tabletop/faction_seats.rs`, covered by its unit tests), and
    //    `Host::dismiss` leaves the faction `Player::Nobody` / `SeatState::Gone` with its choice open.
    let key2 = h
        .agents
        .start(Directorio, Client::ClaudeCode, Instant::now(), || {})
        .unwrap();
    h.table
        .human(move |host, _| send(host.start_fresh(Directorio, &key2)));
    let news = h.wait_news(SOON);
    assert_eq!(news.len(), 1);
    assert_eq!(
        (news[0].faction, news[0].asked),
        (Directorio, Asked::StartFresh)
    );
    let Became::Failed(ref why) = news[0].became else {
        panic!("expected Failed StartFresh, got {:?}", news[0].became);
    };
    assert!(!why.client_runs, "{why}");
    assert_eq!(
        why.why,
        "Claude Code started, and ended before its agent sat down."
    );
    h.table.human(|host, _| send(host.dismiss(Directorio)));
    assert_eq!(
        h.table.human(|host, _| host.players()),
        [Player::Human, Player::Human, Player::Nobody, Player::Agent]
    );
    assert_eq!(
        h.table
            .human(|host, room| host.state(Directorio, room.session.game(), Instant::now())),
        SeatState::Gone
    );
    assert_eq!(h.table.human(|_, room| room.session.observe().revision), 5);
    assert!(h.table.human(|_, room| room.commits.is_empty()));

    // 3. Successful Start fresh -> `directorio-3` sits and holds its real Host identity.
    let key3 = h
        .agents
        .start(Directorio, Client::ClaudeCode, Instant::now(), || {})
        .unwrap();
    h.table
        .human(move |host, _| send(host.start_fresh(Directorio, &key3)));
    assert_eq!(
        h.wait_news(SOON),
        [News {
            faction: Directorio,
            asked: Asked::StartFresh,
            became: Became::Called,
        }]
    );
    assert_eq!(
        h.table.human(|host, _| host.player(Directorio)),
        Player::Agent
    );
    let launch3: Launch = serde_json::from_str(
        &fs::read_to_string(h.sessions_dir().join("directorio-3.seat")).unwrap(),
    )
    .unwrap();

    // 4. Replace running `directorio-3` with `directorio-4` (`Start fresh`): verify `directorio-3`'s
    //    REAL previously-joined identity cannot act while the pending choice is open.
    let launch4 = Launch::new(&h.rooms, Directorio, Client::ClaudeCode).unwrap();
    assert_eq!(launch4.window, "directorio-4");
    let key4 = launch4.key.clone();
    let close_dir3 = h
        .table
        .human(move |host, _| host.start_fresh(Directorio, &key4));
    h.signal(
        "directorio-3",
        "call_choose",
        &json!({"revision": 5, "id": "5:directorio:pass"}).to_string(),
    );
    h.wait_log("directorio-3", "Another session plays Directorio now", SOON);
    let late_dir3 = h
        .mcp_replies("directorio-3")
        .into_iter()
        .last()
        .expect("directorio-3 late reply");
    assert_eq!(late_dir3["result"]["isError"], json!(true), "{late_dir3}");
    assert_eq!(h.table.human(|_, room| room.session.observe().revision), 5);
    assert!(h.table.human(|_, room| room.commits.is_empty()));

    // Now close `directorio-3` and start `directorio-4` through `Official`.
    send(close_dir3);
    let official = Official::new(&h.rooms.data, h.program.clone());
    official.end(&launch3);
    assert_eq!(official.start(&launch4, &|| false), Ok(()));
    assert_eq!(
        h.table.human(|host, _| host.players()),
        [Player::Human, Player::Human, Player::Agent, Player::Agent]
    );
    let dir4_reply = h.mcp_reply("directorio-4", 3);
    h.assert_look_privacy(Directorio, &launch4.key, &dir4_reply, true);

    // `directorio-4` commits the pending revision 5 choice exactly once.
    h.signal(
        "directorio-4",
        "call_choose",
        &json!({"revision": 5, "id": "5:event:shaded"}).to_string(),
    );
    assert!(h.table.comes(SOON, |_, room| room.commits.len() == 1));
    assert_eq!(
        h.table.human(|_, room| room.commits.clone()),
        [(Directorio, "5:event:shaded".to_owned())]
    );
    assert_eq!(h.table.human(|_, room| room.session.observe().revision), 6);

    // 5. Take back Directorio at revision 6 (`6:resolve-shaded` open): `directorio-4`'s real
    //    previously-joined identity is refused, Syndicate stays Agent and keeps working, and
    //    the human commits the choice once.
    h.agents.give_up(Directorio);
    let close_dir4 = h.table.human(|host, _| host.take_back(Directorio));
    h.signal(
        "directorio-4",
        "call_choose",
        &json!({"revision": 6, "id": "6:resolve-shaded"}).to_string(),
    );
    h.wait_log("directorio-4", "The human plays Directorio now", SOON);
    let late_dir4 = h
        .mcp_replies("directorio-4")
        .into_iter()
        .last()
        .expect("directorio-4 late reply");
    assert_eq!(late_dir4["result"]["isError"], json!(true), "{late_dir4}");
    assert_eq!(h.table.human(|_, room| room.session.observe().revision), 6);
    assert_eq!(h.table.human(|_, room| room.commits.len()), 1);
    send(close_dir4);
    official.end(&launch4);

    // Only Directorio changed hands; Syndicate still plays and sees only Syndicate's view.
    assert_eq!(
        h.table.human(|host, _| host.players()),
        [Player::Human, Player::Human, Player::Human, Player::Agent]
    );
    assert_eq!(
        h.table.human(|host, _| host.player(Government)),
        Player::Human
    );
    h.signal("syndicate-1", "call_look", "");
    h.wait_log("syndicate-1", "called:look:4", SOON);
    let syn_look = h.mcp_reply("syndicate-1", 4);
    h.assert_look_privacy(Syndicate, &syn_key, &syn_look, false);

    // Human commits `6:resolve-shaded` cleanly.
    h.table
        .human(|_, room| play(&mut room.session, "resolve-shaded"));
    assert_eq!(h.table.human(|_, room| room.session.observe().revision), 7);
    assert_eq!(h.table.human(|_, room| room.commits.len()), 1);
}

// --- Real production-clock timeout scenarios (run in parallel in `run`) ------------------

/// Busy client stays at work for the 90s `TO_BE_IDLE` limit -> receives NO reminder, returns
/// `AtWork`, and allows a subsequent Wake without replacing the session.
fn timeout_busy_wake_90s_allows_another_wake() {
    let mut h = Harness::open(&[Client::ClaudeCode]);
    h.set_plan(
        "directorio-1",
        &Plan {
            quick_call: true,
            start_busy: true,
            ..Plan::default()
        },
    );
    h.hand_over(Directorio, Client::ClaudeCode);
    assert_eq!(
        h.wait_news(SOON),
        [News {
            faction: Directorio,
            asked: Asked::HandOver,
            became: Became::Called,
        }]
    );
    h.wait_log("directorio-1", "typed:", SOON);
    assert_eq!(h.typed_lines("directorio-1"), [GAME.opening]);

    let began = Instant::now();
    h.agents.wake(Directorio, began, || {}).unwrap();
    let news = h.wait_news(Duration::from_secs(120));
    let elapsed = began.elapsed();
    assert!(
        elapsed >= Duration::from_secs(89) && elapsed <= Duration::from_secs(105),
        "expected ~90s busy wait, got {elapsed:?}"
    );
    assert_eq!(news.len(), 1);
    assert_eq!((news[0].faction, news[0].asked), (Directorio, Asked::Wake));
    let Became::AtWork(ref why) = news[0].became else {
        panic!("expected AtWork, got {:?}", news[0].became);
    };
    assert!(why.client_runs, "{why}");
    assert!(
        why.why
            .contains("did not come back to its prompt, so its agent was not woken"),
        "{why}"
    );
    assert_eq!(
        h.typed_lines("directorio-1"),
        [GAME.opening],
        "busy client must receive no reminder"
    );
    assert!(
        !h.agents.woken(Directorio),
        "AtWork must allow another Wake without replacing the session"
    );

    // Client becomes idle and a second Wake succeeds on the SAME session.
    h.signal("directorio-1", "go_idle", "");
    h.agents.wake(Directorio, Instant::now(), || {}).unwrap();
    h.wait_log("directorio-1", GAME.returning, SOON);
    h.signal("directorio-1", "call_look", "");
    assert_eq!(
        h.wait_news(SOON),
        [News {
            faction: Directorio,
            asked: Asked::Wake,
            became: Became::Called,
        }]
    );
    assert_eq!(
        h.typed_lines("directorio-1"),
        [GAME.opening, GAME.returning]
    );
}

/// 60s `TO_ARRIVE` arrival timeout: `Official` + `Agents` emit
/// `News { asked: Asked::HandOver, became: Became::Failed(why) }` (`!why.client_runs`)
/// preserving both `Missing::Tools` (`no_tools`) and `Missing::Prompt` (`not_up`) failure
/// messages for `FactionSeats::hear` (`src/tabletop/faction_seats.rs`, covered by its unit
/// tests), and `Host::take_back` leaves the factions `Player::Human`.
fn timeout_startup_not_ready_60s() {
    let mut h = Harness::open(&[Client::ClaudeCode]);
    h.set_plan(
        "directorio-1",
        &Plan {
            skip_list: true,
            ..Plan::default()
        },
    );
    h.set_plan(
        "syndicate-1",
        &Plan {
            skip_prompt: true,
            ..Plan::default()
        },
    );
    let began = Instant::now();
    h.hand_over(Directorio, Client::ClaudeCode);
    h.hand_over(Syndicate, Client::ClaudeCode);

    let mut collected = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(90);
    while collected.len() < 2 {
        assert!(Instant::now() < deadline, "got only {collected:?}");
        if h.agents.has_news() {
            collected.extend(h.agents.news());
        } else {
            thread::sleep(Duration::from_millis(50));
        }
    }
    let elapsed = began.elapsed();
    assert!(
        elapsed >= Duration::from_secs(59) && elapsed <= Duration::from_secs(80),
        "expected ~60s arrival timeout, got {elapsed:?}"
    );
    for faction in [Directorio, Syndicate] {
        let item = collected
            .iter()
            .find(|item| item.faction == faction)
            .unwrap();
        assert_eq!(item.asked, Asked::HandOver);
        let Became::Failed(ref why) = item.became else {
            panic!("{faction:?}: expected Failed, got {:?}", item.became);
        };
        assert!(!why.client_runs, "{why}");
        let expected = match faction {
            Directorio => "Claude Code started, and did not connect to the table.",
            Syndicate => "Claude Code started, and never got ready.",
            _ => unreachable!(),
        };
        assert_eq!(why.why, expected);
        assert!(
            h.typed_lines(&format!("{}-1", faction.slug())).is_empty(),
            "not-ready client must receive no typed line"
        );
        h.agents.give_up(faction);
        h.table.human(move |host, _| send(host.take_back(faction)));
        assert_eq!(
            h.table.human(move |host, _| host.player(faction)),
            Player::Human
        );
    }
}

/// 240s (`TO_ARRIVE + TO_CALL`) silence timeout from window opening: becoming ready after
/// 20s does NOT restart the clock; `Official` + `Agents` emit `Asked::HandOver` +
/// `Became::Silent` (`client_runs: true`), `Agents::unheard` is set, and `Host` keeps
/// the faction `Player::Nobody`.
fn timeout_startup_silent_240s_clock_not_restarted() {
    let mut h = Harness::open(&[Client::ClaudeCode]);
    h.set_plan(
        "directorio-1",
        &Plan {
            delay_before_list_ms: 20_000,
            ..Plan::default()
        },
    );
    let began = Instant::now();
    h.hand_over(Directorio, Client::ClaudeCode);
    h.wait_log("directorio-1", GAME.opening, Duration::from_secs(40));
    let up_at = began.elapsed();
    assert!(
        up_at >= Duration::from_secs(19),
        "expected delayed ready (~20s), got {up_at:?}"
    );

    let news = h.wait_news(Duration::from_secs(260));
    let elapsed = began.elapsed();
    assert!(
        elapsed >= Duration::from_secs(238) && elapsed <= Duration::from_secs(253),
        "expected ~240s from opening (not restarted at {up_at:?}), got {elapsed:?}"
    );
    assert_eq!(news.len(), 1);
    assert_eq!(
        (news[0].faction, news[0].asked),
        (Directorio, Asked::HandOver)
    );
    let Became::Silent(ref why) = news[0].became else {
        panic!("expected Silent, got {:?}", news[0].became);
    };
    assert!(why.client_runs, "{why}");
    assert!(
        why.why
            .contains("Claude Code is running, and nothing comes from its agent."),
        "{why}"
    );
    assert!(h.agents.unheard(Directorio, Instant::now()).is_some());
    assert_eq!(
        h.table.human(|host, _| host.player(Directorio)),
        Player::Nobody
    );
    assert_eq!(h.typed_lines("directorio-1"), [GAME.opening]);
}

/// Separate 180s `TO_CALL` wait after Wake: earlier requests cannot establish recovery;
/// silence emits `Asked::Wake` + `Became::Silent` (`client_runs: true`) and leaves the
/// faction `Player::Agent` with its choice open.
fn timeout_wake_silent_180s() {
    let mut h = Harness::open(&[Client::Codex]);
    h.set_plan(
        "directorio-1",
        &Plan {
            quick_call: true,
            ..Plan::default()
        },
    );
    h.hand_over(Directorio, Client::Codex);
    assert_eq!(
        h.wait_news(SOON),
        [News {
            faction: Directorio,
            asked: Asked::HandOver,
            became: Became::Called,
        }]
    );

    let began = Instant::now();
    h.agents.wake(Directorio, began, || {}).unwrap();
    h.wait_log("directorio-1", GAME.returning, SOON);
    let typed_at = Instant::now();
    let news = h.wait_news(Duration::from_secs(210));
    let wait_elapsed = typed_at.elapsed();
    assert!(
        wait_elapsed >= Duration::from_secs(177) && wait_elapsed <= Duration::from_secs(195),
        "expected ~180s wake silence wait, got {wait_elapsed:?}"
    );
    assert_eq!(news.len(), 1);
    assert_eq!((news[0].faction, news[0].asked), (Directorio, Asked::Wake));
    let Became::Silent(ref why) = news[0].became else {
        panic!("expected Silent after Wake, got {:?}", news[0].became);
    };
    assert!(why.client_runs, "{why}");
    assert!(
        why.why
            .contains("Codex is running, and nothing comes from its agent."),
        "{why}"
    );
    assert_eq!(h.typed_lines("directorio-1"), [GAME.returning]);
    assert_eq!(
        h.table.human(|host, _| host.player(Directorio)),
        Player::Agent
    );
    assert_eq!(h.table.human(|_, room| room.session.observe().revision), 5);
}
