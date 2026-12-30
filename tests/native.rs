#![cfg(feature = "tabletop")]
//! Real application/seat/client regression. Requires the accepted local card faces.
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    process::Command,
};

/// A seed whose Kidnap die is a 3.
const SEED: u64 = 5;

#[path = "native/available_forces.rs"]
mod available_forces;
#[path = "native/card_17_attack.rs"]
mod card_17_attack;
#[path = "native/card_17_infiltrate.rs"]
mod card_17_infiltrate;
#[path = "native/card_advance.rs"]
mod card_advance;
#[path = "native/card_piles.rs"]
mod card_piles;
#[path = "native/construct.rs"]
mod construct;
#[path = "native/faction_seats.rs"]
mod faction_seats;
#[path = "native/focus_mark.rs"]
mod focus_mark;
#[path = "native/force_travel.rs"]
mod force_travel;
#[path = "support/inspection_only.rs"]
mod inspection_only;
#[path = "native/map_keys.rs"]
mod map_keys;
#[path = "native/newspaper.rs"]
mod newspaper;
#[path = "native/pile_tags.rs"]
mod pile_tags;
#[path = "native/proclamation_reader.rs"]
mod proclamation_reader;
#[path = "native/seat_controls.rs"]
mod seat_controls;
#[path = "native/space_reason.rs"]
mod space_reason;
#[path = "native/syndicate_card_20.rs"]
mod syndicate_card_20;

/// The opening's inspection-only option component (`option:<INSPECTION_ONLY>`).
fn inspection_only_option() -> String {
    format!("option:{}", inspection_only::INSPECTION_ONLY)
}

/// The inspection-only action is offered, and every choice of it is unsupported. A
/// regression that captures or commits that option as a refusal checks this first, so it
/// fails here, by name, once the option becomes playable.
fn assert_inspection_only(app: &mut Native) {
    let action = inspection_only::INSPECTION_ONLY;
    let table = app.table();
    let supported: Vec<bool> = table["observation"]["choices"]
        .as_array()
        .expect("choices")
        .iter()
        .filter(|c| {
            c["id"]
                .as_str()
                .and_then(|id| id.split_once(':').map(|(_, action)| action))
                .is_some_and(|a| a == action)
        })
        .map(|c| c["supported"] == true)
        .collect();
    assert!(!supported.is_empty(), "{action} is not offered");
    assert!(
        supported.iter().all(|s| !s),
        "{action} became playable: change `tests/support/inspection_only.rs`"
    );
}

fn choice_part<'a>(view: &'a Value, name: &str) -> &'a Value {
    view["table"]["choice_parts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|part| part["part"] == name)
        .unwrap_or_else(|| panic!("missing choice panel part: {name}"))
}

/// Whether a line of the app's log is a warning or an error: its level stands within the
/// first words, after the time and a colour code.
fn is_problem(line: &str) -> bool {
    line.split_whitespace()
        .take(3)
        .any(|word| word.contains("WARN") || word.contains("ERROR"))
}

fn seat_failure(request: &Value, stdout: &[u8]) -> String {
    let reply: Value = match serde_json::from_slice(stdout) {
        Ok(reply) => reply,
        Err(error) => return format!("seat reply could not be decoded: {error}"),
    };
    let error = reply["error"].as_str().unwrap_or("seat reply has no error");
    let target = ["choice", "component", "focused"]
        .into_iter()
        .find_map(|field| request[field].as_str());
    let revision_bound_name = target
        .and_then(|name| name.strip_prefix("option:"))
        .zip(reply["revision"].as_u64())
        .map(|(name, revision)| format!("{revision}:{name}"));
    let controls = reply["table"]["controls"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|control| {
            let name = control["name"].as_str()?;
            let choice = control["choice"].as_bool()?;
            let option_match = choice && revision_bound_name.as_deref() == Some(name);
            (Some(name) == target || option_match).then(|| json!({"name": name, "choice": choice}))
        })
        .collect::<Vec<_>>();
    format!("{error}\nmatching controls: {}", Value::Array(controls))
}

struct Native {
    root: PathBuf,
    cards: PathBuf,
    socket: PathBuf,
    save: PathBuf,
    step: usize,
    /// Whether an app was launched and not yet told to quit.
    live: bool,
}

impl Native {
    /// Where the detached app writes its log: beside the socket.
    fn runtime_log(&self) -> PathBuf {
        let mut log = self.socket.as_os_str().to_owned();
        log.push(".log");
        log.into()
    }

    #[track_caller]
    fn spawn_seat(&mut self, args: &[&str], label: &str) -> Vec<u8> {
        assert!(!self.live, "{label}: quit the running app first");
        let output = Command::new(env!("CARGO_BIN_EXE_cuba-libre"))
            .args(args)
            .envs(self.env())
            .output()
            .unwrap();
        std::fs::write(
            self.root.join(format!("{}-launch.stdout", self.step)),
            &output.stdout,
        )
        .unwrap();
        std::fs::write(
            self.root.join(format!("{}-launch.stderr", self.step)),
            &output.stderr,
        )
        .unwrap();
        self.step += 1;
        assert!(
            output.status.success(),
            "{label}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        self.live = true;
        output.stdout
    }

    fn launch(&mut self) {
        self.launch_size("1920x1280");
    }
    /// Launches the app, on a save of a known die when there is none yet: a regression
    /// whose steps follow a Kidnap roll then passes or fails alike on every run. In #179
    /// one passed until the die rolled 1.
    fn launch_size(&mut self, size: &str) {
        let previous = unfolded_record_replacement::previous_path(&self.save);
        if !self.save.exists() && !previous.exists() {
            use cuba_libre_unfolded::save::Session;
            drop(Session::create_seeded(&self.save, Session::KIDNAP_ROLLS_1).unwrap());
        }
        self.launch_as_is(size);
    }
    /// Launches the app on the save as it is: with none, the app creates its own and
    /// draws its seed.
    #[track_caller]
    fn launch_as_is(&mut self, size: &str) {
        let cards = self.cards.to_str().unwrap().to_owned();
        let save = self.save.to_str().unwrap().to_owned();
        let socket = self.socket.to_str().unwrap().to_owned();
        self.spawn_seat(
            &[
                "--cards",
                &cards,
                "--save",
                &save,
                "--agent-seat",
                "--seat-size",
                size,
                "--socket",
                &socket,
            ],
            "launch",
        );
    }
    /// Sends one seat request and returns its reply. Each settled table must also show its
    /// space's reason inside the tag's row (#170).
    #[track_caller]
    fn request(&mut self, request: Value, success: bool) -> Value {
        let reply = self.send(&request, success);
        if success && reply["table"]["settled"] == true {
            assert_status_reason_fits(&reply);
        }
        reply
    }
    /// The table as it is now.
    #[track_caller]
    fn table(&mut self) -> Value {
        self.observe()
    }
    /// The table once nothing on it moves.
    #[track_caller]
    fn settled_table(&mut self) -> Value {
        self.request(json!({"op":"settle"}), true)
    }
    fn send(&mut self, request: &Value, success: bool) -> Value {
        let output = Command::new(env!("CARGO_BIN_EXE_cuba-tools"))
            .args(["seat", self.socket.to_str().unwrap(), &request.to_string()])
            .output()
            .unwrap();
        let response_path = self.root.join(format!("{:03}-response.jsonl", self.step));
        let request_path = self.root.join(format!("{:03}-request.json", self.step));
        std::fs::write(&response_path, &output.stdout).unwrap();
        std::fs::write(&request_path, serde_json::to_vec(request).unwrap()).unwrap();
        self.step += 1;
        // The table hears at any moment what became of an agent's start, and asks to be
        // settled then. A request that it refuses for that did nothing.
        let busy = b"The table is busy (faction seats); settle first.";
        let refused = success && !output.status.success();
        if refused && output.stdout.windows(busy.len()).any(|it| it == busy) {
            self.send(&json!({"op":"settle"}), true);
            return self.send(request, true);
        }
        assert_eq!(
            output.status.success(),
            success,
            "request {request}: {}\nrequest file: {}\nresponse file: {}\n{}",
            seat_failure(request, &output.stdout),
            request_path.display(),
            response_path.display(),
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
            panic!(
                "could not decode seat reply {}: {error}",
                response_path.display()
            )
        })
    }
    #[track_caller]
    fn observe(&mut self) -> Value {
        self.request(json!({"op":"observe"}), true)
    }
    fn point(&mut self, component: &str) -> Value {
        let revision = self.table()["observation"]["revision"].as_u64().unwrap();
        self.request(
            json!({"op":"point","revision":revision,"component":component}),
            true,
        );
        self.request(json!({"op":"settle"}), true)
    }
    /// Activates `component` at `revision` and returns the reply of the settle that
    /// follows, which carries the whole table.
    fn activate(&mut self, component: &str, revision: u64) -> Value {
        self.request(
            json!({"op":"activate","revision":revision,"component":component}),
            true,
        );
        self.request(json!({"op":"settle"}), true)
    }
    /// Submits `action` through its control. At the action choice (#69) an option is
    /// committed by pinning its row and then pressing the commit, as a player does.
    /// Returns the reply of the last request, a settle, which carries the table.
    fn choose(&mut self, action: &str) -> Value {
        let mut view = self.table();
        let mut revision = view["observation"]["revision"].as_u64().unwrap();
        if view["observation"]["action"] == "Open" && matches!(action, "pass" | "terror") {
            if view["table"]["choice"]["pinned"] != action {
                self.activate(&format!("option:{action}"), revision);
            }
            view = self.table();
            assert_eq!(view["table"]["choice"]["pinned"], action, "pinned");
            revision = view["observation"]["revision"].as_u64().unwrap();
        }
        // During Terror a step is committed by pinning its row and then pressing the
        // commit at the panel's foot (EX-A, #84). Opening a pending request's decision
        // is the commit's default, so a pinned withdrawal is unpinned first.
        let terror =
            view["observation"]["action"] == "Terror" && view["observation"]["finished"] == false;
        // A Terror target is a map space, chosen on the map only (#171).
        if terror && let Some(space) = action.strip_prefix("terror:") {
            return self.pick(space, action);
        }
        // So is the space of an Assault plan (#169): `assault:<space>:<plan>`.
        if view["observation"]["executing"] == "Government"
            && let Some((space, _)) = action
                .strip_prefix("assault:")
                .and_then(|rest| rest.split_once(':'))
        {
            return self.pick(space, action);
        }
        let pinned = view["table"]["choice"]["pinned"].clone();
        if terror && is_step(action) && pinned != action {
            self.activate(&format!("step:{action}"), revision);
            let view = self.table();
            assert_eq!(view["table"]["choice"]["pinned"], action, "pinned");
        } else if terror && action == "reopen" && pinned.is_string() && pinned != "transfer" {
            self.activate(&format!("step:{}", pinned.as_str().unwrap()), revision);
        }
        // A transfer's amount and, while composing, its counterpart and direction are
        // set in the modal before its button submits them (#71).
        let parts: Vec<&str> = action.split(':').collect();
        let amount = match parts[..] {
            [verb @ ("give" | "ask"), other, n] => {
                let key = ["government", "26july", "directorio", "syndicate"]
                    [other.parse::<usize>().unwrap()];
                self.activate(&format!("transfer:tab:{key}"), revision);
                self.activate(&format!("transfer:direction:{verb}"), revision);
                Some(n)
            }
            ["authorize", n] => Some(n),
            _ => None,
        };
        if let Some(n) = amount {
            self.type_amount(n);
        }
        self.request(
            json!({"op":"activate","revision":revision,"choice":format!("{revision}:{action}")}),
            true,
        );
        self.request(json!({"op":"settle"}), true)
    }
    /// Commits `action` in `space` as a player does on the map (#171, #169): a click
    /// on the space opens its popover, a click on the row chooses it when another row
    /// is chosen, and the popover's one button commits it. An open tag over the map, or
    /// another space's popover, is closed first with Escape, and a pointer resting on
    /// a step moves to the panel's commit, so no step's tag covers the space. Returns
    /// the reply of the last settle.
    fn pick(&mut self, space: &str, action: &str) -> Value {
        let view = self.table();
        let revision = view["observation"]["revision"].as_u64().unwrap();
        let other =
            view["table"]["popover"].is_object() && view["table"]["popover"]["space"] != space;
        if !view["table"]["briefing"].is_null() || other {
            self.request(json!({"op":"key","revision":revision,"key":"Escape"}), true);
            self.request(json!({"op":"settle"}), true);
        }
        if !self.table()["table"]["briefing"].is_null() {
            // Assault's panel is the action-choice panel, whose commit has its name.
            self.point(if view["observation"]["executing"] == "Government" {
                "choice-commit"
            } else {
                "execution-commit"
            });
        }
        let view = self.table();
        assert!(
            view["table"]["briefing"].is_null(),
            "{}",
            view["table"]["briefing"]
        );
        if view["table"]["popover"]["space"] != space {
            self.activate(&format!("space:{space}"), revision);
        }
        let id = format!("{revision}:{action}");
        let row = |view: &Value| -> Value {
            view["table"]["popover"]["card"]["rows"]
                .as_array()
                .unwrap_or_else(|| panic!("no popover on {space}: {}", view["table"]))
                .iter()
                .find(|r| r["choice"] == id.as_str())
                .unwrap_or_else(|| panic!("{space}'s popover lists no {id}: {}", view["table"]))
                .clone()
        };
        if row(&self.table())["chosen"] != true {
            self.activate(&format!("popover:row:{action}"), revision);
        }
        let chosen = row(&self.table());
        assert_eq!(chosen["chosen"], true, "{chosen}");
        assert!(chosen["button"].is_string(), "{chosen}");
        // The commit's settle waits for the hover dwell where the card was.
        let committed = self.activate("popover:commit", revision);
        assert_eq!(
            committed["observation"]["revision"].as_u64().unwrap(),
            revision + 1,
            "{action} committed by {space}'s popover"
        );
        committed
    }
    /// Types an amount into the transfer modal's field: clears it, then the digits.
    fn type_amount(&mut self, digits: &str) {
        let revision = self.table()["observation"]["revision"].as_u64().unwrap();
        for _ in 0..2 {
            self.request(
                json!({"op":"key","key":"Backspace","revision":revision}),
                true,
            );
        }
        for digit in digits.chars() {
            self.request(
                json!({"op":"key","key":digit.to_string(),"revision":revision}),
                true,
            );
        }
        self.request(json!({"op":"settle"}), true);
        assert_eq!(
            self.table()["table"]["transfer"]["state"]["entry"],
            digits,
            "typed amount"
        );
    }
    /// Removes `n` of a 26July group through removal mode's real route (#73): a click
    /// on the piece opens its popover, the stepper sets the quantity and Remove
    /// commits the authority's choice for that quantity. `group` is `space:group` as
    /// removal ids name it.
    fn remove(&mut self, group: &str, n: u8) {
        let revision = self.table()["observation"]["revision"].as_u64().unwrap();
        // As a player would: rest on the piece, then click it.
        self.point(&format!("piece:{}", piece(group)));
        self.activate(&format!("piece:{}", piece(group)), revision);
        for _ in 1..n {
            self.activate("popover:quantity:plus", revision);
        }
        let popover = self.table()["table"]["popover"].clone();
        assert_eq!(popover["piece"], group, "{popover}");
        assert_eq!(
            popover["card"]["rows"][0]["choice"],
            format!("{revision}:remove:{group}:{n}"),
            "{popover}"
        );
        // The commit's settle waits for the hover dwell where the card was.
        let committed = self.activate("popover:commit", revision);
        assert_eq!(
            committed["observation"]["revision"].as_u64().unwrap(),
            revision + 1
        );
    }
    /// Rolls the opened Kidnap, lets the die land, and closes it with Continue so the
    /// panel offers the Terror choices again (#74).
    fn roll(&mut self) {
        self.choose("kidnap:roll");
        let revision = self.table()["observation"]["revision"].as_u64().unwrap();
        self.activate("kidnap-die:continue", revision);
    }
    fn capture(&mut self, name: &str) {
        self.request(
            json!({"op":"capture","path":self.root.join(format!("{name}.png"))}),
            true,
        );
    }
    /// Step the seat's clock `steps` steps of 16,666,667 ns with no input. The reply
    /// takes every step asked for and leaves the table settled.
    fn advance(&mut self, steps: u32) -> Value {
        let advanced = self.request(json!({"op":"advance","steps":steps}), true);
        assert_eq!(advanced["steps"], steps, "{advanced}");
        assert_eq!(
            advanced["table"]["settled"], true,
            "advancing never holds the table: {advanced}"
        );
        advanced
    }
    /// Ends the app, waits until it has removed its sockets, and fails if it logged a warning
    /// or an error.
    #[track_caller]
    fn quit(&mut self) {
        self.request(json!({"op":"quit"}), true);
        self.live = false;
        let sockets = [
            self.socket.clone(),
            self.socket.with_file_name("players.sock"),
        ];
        let end = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while sockets.iter().any(|socket| socket.exists()) {
            assert!(
                std::time::Instant::now() < end,
                "the app did not close its sockets"
            );
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let log = std::fs::read_to_string(self.runtime_log()).unwrap();
        let problems: Vec<&str> = log.lines().filter(|line| is_problem(line)).collect();
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }
}
/// A step of the EX-A execution panel, which commits only after its row is pinned.
fn is_step(action: &str) -> bool {
    matches!(
        action,
        "kidnap" | "transfer" | "remove" | "terror:finish" | "back-to-choice"
    )
}
/// The seat's name for a 26July group's piece: `santiago:underground` is the piece
/// `santiago M26 Guerrilla Underground`.
fn piece(group: &str) -> String {
    let (space, group) = group.split_once(':').unwrap();
    let kind = match group {
        "base" => "Base Ordinary",
        "active" => "Guerrilla Active",
        _ => "Guerrilla Underground",
    };
    format!("{space} M26 {kind}")
}
impl Drop for Native {
    fn drop(&mut self) {
        if self.live {
            let _ = Command::new(env!("CARGO_BIN_EXE_cuba-tools"))
                .args(["seat", self.socket.to_str().unwrap(), "{\"op\":\"quit\"}"])
                .output();
            assert!(
                std::thread::panicking(),
                "the test ended without `quit`, which reads the app's log"
            );
        }
        // The app's own log can explain a failed request, and it goes with the socket's folder.
        if std::thread::panicking() {
            let kept = self.root.join("app.log");
            if std::fs::copy(self.runtime_log(), &kept).is_ok() {
                eprintln!("The app's log: {}", kept.display());
            }
        }
    }
}

/// A native app together with the directory its seat socket lies in, for a helper that
/// makes both. The app is the first field, so it is dropped first and its `quit` still
/// reaches the socket.
struct NativeRun {
    app: Native,
    _socket: tempfile::TempDir,
}
impl std::ops::Deref for NativeRun {
    type Target = Native;
    fn deref(&self) -> &Native {
        &self.app
    }
}
impl std::ops::DerefMut for NativeRun {
    fn deref_mut(&mut self) -> &mut Native {
        &mut self.app
    }
}

/// Prepare a native test's lead-up through the same checked save path as play.
fn submit_setup(session: &mut cuba_libre_unfolded::save::Session, actions: &[&str]) {
    for action in actions {
        let view = session.observe();
        let choice = view
            .choices
            .iter()
            .find(|choice| choice.action() == *action)
            .unwrap_or_else(|| {
                panic!(
                    "Setup action {action} is missing at revision {}",
                    view.revision
                )
            });
        session
            .submit(choice.owner, view.revision, &choice.id)
            .unwrap();
    }
}

fn assert_status_geometry(status: &Value) {
    let rect =
        |key: &str| -> [f64; 4] { std::array::from_fn(|i| status[key][i].as_f64().unwrap()) };
    let tag = rect("bounds");
    let region = rect("region_bounds");
    let viewport = rect("viewport");
    assert!(
        tag[0] >= viewport[0]
            && tag[1] >= viewport[1]
            && tag[2] <= viewport[2]
            && tag[3] <= viewport[3]
    );
    assert!(
        tag[2] < region[0] || tag[0] > region[2] || tag[3] < region[1] || tag[1] > region[3],
        "tag overlaps its region: {status}"
    );
    for other in status["occupied_bounds"].as_array().unwrap() {
        let r: [f64; 4] = std::array::from_fn(|i| other[i].as_f64().unwrap());
        assert!(
            tag[2] < r[0] || tag[0] > r[2] || tag[3] < r[1] || tag[1] > r[3],
            "tag covers a region or piece label: {status}"
        );
    }
    let dx = status["leader"][0][0].as_f64().unwrap() - status["leader"][1][0].as_f64().unwrap();
    let dy = status["leader"][0][1].as_f64().unwrap() - status["leader"][1][1].as_f64().unwrap();
    assert!(
        dx.hypot(dy) >= 15.,
        "leader needs visible separation: {status}"
    );
}

/// Whenever a hovered space tag draws a decision reason, the laid-out text must
/// fit strictly on one line inside `reason_bounds` (#170, #398 retrospective).
fn assert_status_reason_fits(view: &Value) {
    let status = &view["table"]["status"];
    if !status.is_object() {
        return;
    }
    let Some(reason) = status["reason"].as_str() else {
        return;
    };
    let drawn: Vec<&Value> = view["table"]["status_text"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["reason"] == true)
        .collect();
    assert_eq!(drawn.len(), 1, "{}", view["table"]["status_text"]);
    assert_eq!(drawn[0]["text"], reason);
    let row = rect_of(&status["reason_bounds"]);
    let text = rect_of(&drawn[0]["bounds"]);
    assert!(
        text[1] >= row[1] && text[3] <= row[3] && text[0] >= row[0] && text[2] <= row[2],
        "{}: reason {:?} text {text:?} outside its row {row:?}",
        status["space"],
        reason
    );
}

/// #177: every piece and Terror count stands where it stood `before`, within 2 px. The
/// map's camera has not moved between the two observations and no piece has changed.
fn assert_counts_stay(before: &Value, after: &Value, when: &str) {
    let counts = |view: &Value| -> std::collections::BTreeMap<String, [f64; 4]> {
        let counts = view["table"]["counts"].as_array().unwrap();
        counts
            .iter()
            .map(|c| {
                (
                    c["name"].as_str().unwrap().to_owned(),
                    rect_of(&c["bounds"]),
                )
            })
            .collect()
    };
    let (before, after) = (counts(before), counts(after));
    assert!(!before.is_empty(), "no counts {when}");
    assert!(
        before.keys().eq(after.keys()),
        "{when}: {before:?} then {after:?}"
    );
    for (name, was) in &before {
        let is = after[name];
        assert!(
            was.iter().zip(is).all(|(a, b)| (a - b).abs() <= 2.),
            "{name} {when}: {was:?} then {is:?}"
        );
    }
}

/// #139: the open card tag reads `slot`, lies inside the window, and leaves both cards
/// visible: it overlaps neither card on its pile, nor any part of either pile.
fn assert_card_tag_placed(view: &Value, slot: &str) {
    let card = &view["table"]["card"];
    assert_eq!(card["shown"]["card"], slot, "{card}");
    let plate = rect_of(&card["shown"]["bounds"]);
    let viewport = view["table"]["viewport"].as_array().unwrap();
    let (width, height) = (viewport[0].as_f64().unwrap(), viewport[1].as_f64().unwrap());
    assert!(
        plate[0] >= 0. && plate[1] >= 0. && plate[2] <= width && plate[3] <= height,
        "the tag {plate:?} leaves the {width}x{height} window"
    );
    let cards = card["cards"].as_array().unwrap();
    assert_eq!(cards.len(), 2, "{card}");
    let piles = &view["table"]["piles"];
    let drawn = piles["piles"].as_array().unwrap();
    assert_eq!(drawn.len(), 2, "{piles}");
    let covered = cards
        .iter()
        .map(|card| &card["bounds"])
        .chain(drawn.iter().flat_map(|pile| [&pile["face"], &pile["foot"]]))
        .chain(
            piles["discs"]
                .as_array()
                .unwrap()
                .iter()
                .map(|disc| &disc["bounds"]),
        );
    for bounds in covered {
        let bounds = rect_of(bounds);
        assert!(
            plate[2] <= bounds[0]
                || bounds[2] <= plate[0]
                || plate[3] <= bounds[1]
                || bounds[3] <= plate[1],
            "the tag {plate:?} covers {bounds:?} of the piles"
        );
    }
    for part in card["parts"].as_array().unwrap() {
        let bounds = rect_of(&part["bounds"]);
        assert!(
            bounds[0] >= plate[0] - 0.5
                && bounds[1] >= plate[1] - 0.5
                && bounds[2] <= plate[2] + 0.5
                && bounds[3] <= plate[3] + 0.5,
            "{part} leaves the plate {plate:?}"
        );
    }
}

/// Escape closes the open card tag; nothing in the match changes.
fn close_card_tag(app: &mut Native) {
    let before = app.table();
    let revision = before["observation"]["revision"].as_u64().unwrap();
    app.request(json!({"op":"key","revision":revision,"key":"Escape"}), true);
    let after = app.request(json!({"op":"settle"}), true);
    assert!(
        after["table"]["card"]["shown"].is_null(),
        "{}",
        after["table"]["card"]
    );
    assert_eq!(app.table()["observation"], before["observation"]);
}

fn rect_of(value: &Value) -> [f64; 4] {
    let v: Vec<f64> = value
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n.as_f64().unwrap())
        .collect();
    [v[0], v[1], v[2], v[3]]
}

/// Checks every drawn text that carries inline emblems (#60) and returns how many
/// emblems it checked. Each emblem is 0.9× its type size, lies inside its text's
/// bounds, sits on its line's baseline (the commonest bottom of the letters beside
/// it), and keeps text glued to it ("[S].") on its line.
fn assert_inline_emblems(view: &Value) -> usize {
    let rect = |v: &Value| -> [f64; 4] { std::array::from_fn(|i| v[i].as_f64().unwrap()) };
    let viewport = view["table"]["viewport"].as_array().unwrap();
    let (width, height) = (viewport[0].as_f64().unwrap(), viewport[1].as_f64().unwrap());
    let mut checked = 0;
    for text in view["table"]["inline_text"].as_array().unwrap() {
        let bounds = rect(&text["bounds"]);
        let size = text["font_size"].as_f64().unwrap();
        assert!(
            bounds[0] >= 0. && bounds[1] >= 0. && bounds[2] <= width && bounds[3] <= height,
            "text leaves the window: {text}"
        );
        for emblem in text["emblems"].as_array().unwrap() {
            let at = rect(&emblem["bounds"]);
            assert!(
                at[0] >= bounds[0] - 0.5
                    && at[1] >= bounds[1] - 0.5
                    && at[2] <= bounds[2] + 0.5
                    && at[3] <= bounds[3] + 0.5,
                "emblem clipped by its text: {text}"
            );
            assert!(
                ((at[3] - at[1]) - 0.9 * size).abs() < 0.5,
                "emblem is not 0.9× its type: {text}"
            );
            let baseline = emblem["baseline"]
                .as_f64()
                .expect("letters beside the emblem");
            assert!(
                (at[3] - baseline).abs() <= 1.5,
                "emblem off its baseline: {text}"
            );
            assert_eq!(
                emblem["glued_text_wrapped"], false,
                "glued text wrapped away: {text}"
            );
            checked += 1;
        }
    }
    checked
}

/// The emblems drawn in the text whose words are exactly `words`.
fn emblems_in(view: &Value, words: &str) -> Vec<String> {
    let texts = view["table"]["inline_text"].as_array().unwrap();
    let found: Vec<_> = texts.iter().filter(|t| t["text"] == words).collect();
    assert_eq!(found.len(), 1, "one drawn text {words:?}: {texts:?}");
    found[0]["emblems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["faction"].as_str().unwrap().to_owned())
        .collect()
}

/// Pixels that differ between two captures inside `rect` ([left, top, right, bottom]).
fn changes_within(first: &Path, second: &Path, rect: [f64; 4]) -> usize {
    let a = image::open(first).unwrap().to_rgb8();
    let b = image::open(second).unwrap().to_rgb8();
    assert_eq!(a.dimensions(), b.dimensions());
    (rect[0] as u32..rect[2] as u32)
        .flat_map(|x| (rect[1] as u32..rect[3] as u32).map(move |y| (x, y)))
        .filter(|&(x, y)| a.get_pixel(x, y) != b.get_pixel(x, y))
        .count()
}

/// #74: the Kidnap die lands on the committed face (ADR 0001). For each of the six
/// faces, from #8's seeds whose rolls are known (`tests/integration/kidnap.rs`), the tray in the
/// operation panel matches FigCraft frame C, the die advances with the manual clock and
/// stays unsettled until it lands, the ledger keeps the balances before the roll until
/// then, and the landed die shows the committed face with the result. A restart during
/// the tumble shows the landed die and replays nothing.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and a working Vulkan renderer; inspect retained screenshots separately"]
fn native_kidnap_die_lands_on_each_face_and_restarts_landed() {
    use cuba_libre_unfolded::save::Session;
    let cards = std::env::var_os("CUBA_TEST_CARDS")
        .expect("Set CUBA_TEST_CARDS")
        .into();
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| "local/verification/issue-74".into());
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("die-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards,
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("task.json"),
        root,
        step: 0,
        live: false,
    };
    eprintln!("Kidnap die native evidence: {}", app.root.display());
    // The owner's 3840x2160 display; the AC-B die-presented frame lays it out at
    // 6144x3456 (frame C's tray composed into the AC-B panel).
    let size = "3840x2160";
    let layout: Value =
        serde_json::from_str(include_str!("../art/atlas/atlas-kidnap-tray.layout.json")).unwrap();
    let ratio = 3840. / layout["frame"][0].as_f64().unwrap();
    let scaled = |rect: &Value| -> [f64; 4] {
        let r: Vec<f64> = rect
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap() * ratio)
            .collect();
        [r[0], r[1], r[0] + r[2], r[1] + r[3]]
    };
    let ledger = |view: &Value| -> Vec<String> {
        (0..4)
            .map(|row| {
                view["table"]["top_parts"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|p| p["part"] == format!("ledger-row-{row}-value"))
                    .unwrap()["text"]
                    .as_str()
                    .unwrap()
                    .to_owned()
            })
            .collect()
    };
    let pending = |view: &Value| -> Vec<String> {
        view["table"]["pending"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p.as_str().unwrap().to_owned())
            .collect()
    };
    let rate = 0.5;
    let step = 1. / 60.;
    for (seed, die) in [
        (Session::KIDNAP_ROLLS_1, 1u64),
        (0, 2),
        (5, 3),
        (3, 4),
        (2, 5),
        (1, 6),
    ] {
        // A new save with this seed, created through the save session's seeded entry and
        // prepared to the opened Kidnap the same way: the roll is what each face plays.
        app.save = app.root.join(format!("face-{die}.json"));
        let mut session = Session::create_seeded(&app.save, seed).unwrap();
        submit_setup(&mut session, &["terror", "kidnap"]);
        drop(session);
        app.launch_size(size);
        let opened = app.observe();
        assert_eq!(opened["observation"]["action"], "Terror");
        assert_eq!(ledger(&opened), ["6", "0", "5", "15"]);
        let revision = opened["observation"]["revision"].as_u64().unwrap();
        app.request(
            json!({"op":"activate","revision":revision,"choice":format!("{revision}:kidnap:roll")}),
            true,
        );
        // The result is committed and saved before the die moves.
        let committed = std::fs::read(&app.save).unwrap();
        let saved: Value = serde_json::from_slice(&committed).unwrap();
        let terror = &saved["payload"]["position"]["operations"][0]["steps"]["M26Terror"];
        assert_eq!(terror["kidnap"]["die"], die);
        assert_eq!(terror["kidnap"]["revision"], revision + 1);
        let first = app.request(json!({"op":"settle","steps":16}), true);
        assert_eq!(first["status"], "unsettled", "{first}");
        let first = app.observe();
        let shown = &first["table"]["die"];
        assert_eq!(shown["face"], die);
        assert_eq!(shown["revision"], revision + 1);
        assert_eq!(shown["landed"], false, "{shown}");
        assert!(pending(&first).contains(&"Kidnap die landing".to_owned()));
        assert_eq!(first["table"]["settled"], false);
        assert_eq!(first["observation"]["kidnap"]["die"], die);
        assert_counts_stay(&opened, &first, "in the air");
        // In the air, the ledger keeps the balances before the roll; the standings stay.
        assert_eq!(ledger(&first), ["6", "0", "5", "15"]);
        assert!(
            first["table"]["standings"]
                .as_array()
                .unwrap()
                .iter()
                .all(|s| s["visible"] == true)
        );
        // While the die is presented nothing on the map is targeted or marked, no
        // popover is open and the transfer modal is closed (#72, #73, #71).
        assert!(first["table"]["map_targets"].is_null(), "{first}");
        assert!(first["table"]["removal"].is_null(), "{first}");
        assert!(first["table"]["popover"].is_null(), "{first}");
        assert_eq!(first["table"]["transfer"]["state"]["shown"], false);
        let tray = rect_of(&shown["viewport"]);
        if die == 1 {
            // The tray matches the die-presented frame on all four edges, within 2 px.
            let expected = scaled(&layout["parts"]["kidnap-tray viewport"]);
            for (n, e) in tray.iter().zip(expected) {
                assert!(
                    (n - e).abs() <= 2.,
                    "tray {tray:?} differs from layout {expected:?}"
                );
            }
        }
        app.capture(&format!("face-{die}-air-a"));
        // The manual clock moves the die: six steps advance the clip by 6/60 × 0.5 s.
        app.request(json!({"op":"settle","steps":6}), true);
        let second = app.observe();
        let advanced =
            second["table"]["die"]["seek"].as_f64().unwrap() - shown["seek"].as_f64().unwrap();
        assert!((advanced - 6. * step * rate).abs() < 1e-4, "{advanced}");
        app.capture(&format!("face-{die}-air-b"));
        let moved = changes_within(
            &app.root.join(format!("face-{die}-air-a.png")),
            &app.root.join(format!("face-{die}-air-b.png")),
            tray,
        );
        assert!(moved > 200, "the tumble moved {moved} pixels in the tray");
        if die == 3 {
            // Restart during the tumble: the landed die, never a replay or a reroll.
            let bytes = std::fs::read(&app.save).unwrap();
            app.quit();
            app.launch_size(size);
            let restarted = app.observe();
            assert_counts_stay(&opened, &restarted, "after a restart in the air");
            assert_eq!(restarted["table"]["die"]["landed"], true, "{restarted}");
            assert_eq!(
                restarted["table"]["die"]["seek"],
                restarted["table"]["die"]["duration"]
            );
            assert_eq!(restarted["observation"]["kidnap"]["die"], die);
            assert_eq!(std::fs::read(&app.save).unwrap(), bytes);
            app.capture(&format!("face-{die}-restarted"));
        }
        let landed = app.settled_table();
        assert_eq!(landed["table"]["settled"], true, "{landed}");
        let shown = &landed["table"]["die"];
        assert_eq!(shown["landed"], true);
        assert_eq!(shown["face"], die);
        assert!(shown["seek"].as_f64().unwrap() >= shown["landing"].as_f64().unwrap());
        // On landing: the result names the faction, and the ledger shows the transfer.
        let after = [6 - die, die, 5, 15].map(|v| v.to_string());
        assert_eq!(ledger(&landed), after);
        assert_eq!(
            landed["observation"]["resources"],
            json!([6 - die, die, 5, 15])
        );
        let texts = shown["text"].as_array().unwrap();
        let text = |part: &str| texts.iter().find(|t| t["part"] == part).unwrap().clone();
        assert_eq!(
            text("kidnap-result title")["text"],
            format!("26July rolls {die}")
        );
        assert_eq!(
            text("kidnap-result detail")["text"],
            format!(
                "Kidnap: Government → 26July, {die} Resource{}",
                if die == 1 { "" } else { "s" }
            )
        );
        // The landed top face keeps #67's legibility floor, "about 70 px" at 1920x1080,
        // made explicit as 69.5 px (`die::FACE_FLOOR`); that is 139 px here (the layout
        // scale is twice that of 1920x1080).
        let face_px = shown["top_face"].as_f64().unwrap();
        eprintln!("face {die}: landed top face {face_px:.1} px at 3840x2160");
        assert!(face_px >= 139., "landed face {face_px} px at 3840x2160");
        let part = |name: &str| -> [f64; 4] {
            rect_of(
                &landed["table"]["choice_parts"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|p| p["part"] == name)
                    .unwrap_or_else(|| panic!("no part {name}"))["bounds"],
            )
        };
        let apart =
            |a: [f64; 4], b: [f64; 4]| a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1];
        let ribbon = part("briefing-ribbon");
        let next = part("kidnap-die:continue");
        assert!(
            apart(ribbon, tray),
            "ribbon {ribbon:?} overlaps tray {tray:?}"
        );
        assert!(
            apart(next, tray),
            "Continue {next:?} overlaps tray {tray:?}"
        );
        for t in shown["text"].as_array().unwrap() {
            let bounds = rect_of(&t["bounds"]);
            assert!(apart(bounds, ribbon), "{t} overlaps the ribbon");
            if t["part"] != "panel title" {
                assert!(
                    bounds[1] >= tray[3] - 0.5 && bounds[3] <= next[1] + 0.5,
                    "{t}"
                );
            }
        }
        if die == 1 {
            // Continue and the ribbon match the frame on all four edges, within 2 px.
            for (name, native) in [("kidnap-die:continue", next), ("briefing-ribbon", ribbon)] {
                let expected = scaled(&layout["parts"][name]);
                for (n, e) in native.iter().zip(expected) {
                    assert!(
                        (n - e).abs() <= 2.,
                        "{name}: native {native:?} differs from layout {expected:?}"
                    );
                }
            }
            // Text on left and top, within 2 px.
            for (part, rect) in layout["text"].as_object().unwrap() {
                let expected = scaled(rect);
                let native = rect_of(&text(part)["bounds"]);
                for (n, e) in native.iter().zip(expected).take(2) {
                    assert!(
                        (n - e).abs() <= 2.,
                        "{part}: native {native:?} differs from layout {expected:?}"
                    );
                }
            }
        }
        assert!(
            landed["table"]["notice"]
                .as_str()
                .unwrap()
                .contains(&format!("Kidnap rolled {die}"))
        );
        assert_counts_stay(&opened, &landed, "landed");
        app.capture(&format!("face-{die}-landed"));
        // No presentation timing is saved: the record is the one the commit wrote.
        assert_eq!(std::fs::read(&app.save).unwrap(), committed);
        if die == 2 {
            // The tray never takes a region pick: the seat's pick of Santiago, beside
            // which the panel shows the die, reaches the region and changes nothing.
            let revision = landed["observation"]["revision"].as_u64().unwrap();
            app.activate("space:santiago", revision);
            let picked = app.table();
            assert_eq!(picked["observation"], landed["observation"]);
            assert_eq!(picked["table"]["die"]["landed"], true);
            assert!(picked["table"]["popover"].is_null(), "{picked}");
        }
        if die == 4 {
            // The BRIEFING ribbon still opens the briefing tag beside the panel, and
            // closes it again; the die stays presented and nothing is decided.
            let revision = landed["observation"]["revision"].as_u64().unwrap();
            app.activate("briefing-ribbon", revision);
            let tag = app.table();
            assert_eq!(tag["table"]["choice"]["ribbon"], true, "{tag}");
            assert_eq!(tag["table"]["die"]["landed"], true);
            assert_eq!(tag["observation"], landed["observation"]);
            app.capture(&format!("face-{die}-briefing"));
            app.activate("briefing-ribbon", revision);
            assert_eq!(app.table()["table"]["choice"]["ribbon"], false);
        }
        if die == 5 {
            // Restart on the landed die, which is presented again.
            app.quit();
            app.launch_size(size);
            let restarted = app.observe();
            assert_eq!(restarted["table"]["die"]["landed"], true, "{restarted}");
            assert_counts_stay(&opened, &restarted, "after a restart on the landed die");
            app.capture(&format!("face-{die}-restarted-landed"));
        }
        // Continue returns the panel to Terror: by Enter on the focused control once,
        // otherwise by its button.
        let revision = landed["observation"]["revision"].as_u64().unwrap();
        if die == 1 {
            app.request(
                json!({"op":"key","revision":revision,"key":"Enter","focused":"kidnap-die:continue"}),
                true,
            );
            app.request(json!({"op":"settle"}), true);
        } else {
            app.activate("kidnap-die:continue", revision);
        }
        let continued = app.table();
        assert!(continued["table"]["die"].is_null(), "{continued}");
        assert_counts_stay(&opened, &continued, "after Continue");
        app.capture(&format!("face-{die}-continued"));
        assert_eq!(continued["observation"], landed["observation"]);
        assert_eq!(std::fs::read(&app.save).unwrap(), committed);
        app.choose("terror:santiago:opposition");
        assert_eq!(app.table()["observation"]["owed_terror"], Value::Null);
        app.quit();
    }
}

/// One space's targeting state, as the table reports it.
fn target_state(view: &Value, space: &str) -> String {
    view["table"]["map_targets"]
        .as_array()
        .unwrap_or_else(|| panic!("not targeting: {}", view["table"]["map_targets"]))
        .iter()
        .find(|t| t["space"] == space)
        .unwrap()["state"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// The map states agree with the observation: a space is selectable when one of its
/// actions is supported, blocked when none is but one names a remedy, else not
/// involved; and the visible highlights are exactly each space's own graphic for its
/// state (#167).
fn assert_map_agrees(view: &Value) {
    let choices = view["observation"]["choices"].as_array().unwrap();
    let revision = view["observation"]["revision"].as_u64().unwrap();
    let mut expected_files = vec![];
    for space in ["santiago", "oriente"] {
        let mut here = vec![format!("{revision}:terror:{space}")];
        if space == "santiago" {
            here.push(format!("{revision}:kidnap"));
        }
        let here: Vec<&Value> = choices
            .iter()
            .filter(|c| here.iter().any(|id| c["id"] == id.as_str()))
            .collect();
        let state = if here.iter().any(|c| c["supported"] == true) {
            "selectable"
        } else if here
            .iter()
            .any(|c| !c["remedies"].as_array().unwrap().is_empty())
        {
            "blocked"
        } else {
            "not-involved"
        };
        assert_eq!(target_state(view, space), state, "{space}: {view}");
    }
    // Since #167 every space shows its own graphic for its state: the veil when not
    // involved (Santiago and Oriente too once nothing is left there, #73), else its rule.
    let targets = view["table"]["map_targets"].as_array().unwrap();
    assert_eq!(targets.len(), 13, "{targets:?}");
    for target in targets {
        let space = target["space"].as_str().unwrap();
        let state = target["state"].as_str().unwrap();
        if space != "santiago" && space != "oriente" {
            assert_eq!(state, "not-involved", "{space}");
        }
        expected_files.push(if state == "not-involved" {
            format!("atlas-highlight-veil-{space}.png")
        } else {
            format!("atlas-highlight-{state}-{space}.png")
        });
    }
    expected_files.sort();
    let shown: Vec<String> = view["table"]["highlights"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f.as_str().unwrap().to_owned())
        .collect();
    assert_eq!(shown, expected_files);
}

/// The card is the layout's 340 px wide (at this 1:1 reference scale), beside its
/// anchor rather than over it, inside the window and clear of the Operation panel.
fn assert_popover_placed(view: &Value) {
    let popover = &view["table"]["popover"];
    let [left, top, right, bottom] = rect_of(&popover["bounds"]);
    let anchor = popover["anchor"].as_array().unwrap();
    let ax = anchor[0].as_f64().unwrap();
    assert!((right - left - 340.).abs() <= 2., "{popover}");
    assert!(left >= ax + 38. || right <= ax - 38., "{popover}");
    let map = rect_of(&view["table"]["map_viewport"]);
    assert!(top >= map[1] && bottom <= map[3], "{popover}");
    assert!(right <= 1380., "{popover}");
}

/// The owner's clash rule (#58, carried to #69 and #72): while a space popover is
/// open it wins over the AC-B briefing tag; opening the popover closes the tag, which
/// reopens from the BRIEFING ribbon. Neither changes
/// the match. Pan the map at 3840×2160 so the tag covers Oriente's target and leaves
/// Santiago's target exposed. Both are blocked at 0 Resources.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect retained clash captures"]
fn native_space_popover_closes_the_briefing_tag() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-69"));
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("clash-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS")
            .expect("Set CUBA_TEST_CARDS")
            .into(),
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("clash.json"),
        root,
        step: 0,
        live: false,
    };
    eprintln!("Clash rule evidence: {}", app.root.display());
    app.launch_size("3840x2160");
    app.choose("terror");
    let rev = app.table()["observation"]["revision"].as_u64().unwrap();
    for _ in 0..2 {
        app.request(json!({"op":"key","revision":rev,"key":"KeyW"}), true);
    }
    app.activate("briefing-ribbon", rev);
    let tag = app.table();
    assert_eq!(tag["table"]["briefing"]["option"], "terror");
    assert_eq!(tag["table"]["choice"]["ribbon"], true);
    app.capture("clash-tag-open");
    // A click through the open tag reaches nothing on the map.
    let covered = app.request(
        json!({"op":"activate","revision":rev,"component":"space:oriente"}),
        false,
    );
    assert!(
        covered["error"]
            .as_str()
            .unwrap()
            .contains("not component space:oriente"),
        "{}",
        covered["error"]
    );
    let saved = std::fs::read(&app.save).unwrap();
    app.activate("space:santiago", rev);
    let popover = app.table();
    assert_eq!(popover["table"]["popover"]["pinned"], true);
    assert_eq!(popover["table"]["popover"]["space"], "santiago");
    assert_eq!(popover["table"]["briefing"], Value::Null);
    assert_eq!(popover["table"]["choice"]["ribbon"], false);
    assert_eq!(popover["observation"]["revision"], rev);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);
    app.capture("clash-popover-closes-tag");
    // Clicking Santiago again closes its popover. The next click reopens it.
    app.activate("space:santiago", rev);
    assert_eq!(app.table()["table"]["popover"], Value::Null);
    app.activate("space:santiago", rev);
    assert_eq!(app.table()["table"]["popover"]["space"], "santiago");

    // Orchestrator implementation judgement (#58 carry-forward): whichever opened
    // last wins, and the tag closes by Escape or a click on the map outside it.
    // Opening the tag from the ribbon closes the open popover.
    app.activate("briefing-ribbon", rev);
    let reopened = app.table();
    assert_eq!(reopened["table"]["choice"]["ribbon"], true);
    assert_eq!(reopened["table"]["popover"], Value::Null);
    app.capture("clash-tag-closes-popover");
    // Escape closes the tag; the targets under it are clickable again.
    app.request(json!({"op":"key","revision":rev,"key":"Escape"}), true);
    app.request(json!({"op":"settle"}), true);
    let escaped = app.table();
    assert_eq!(escaped["table"]["choice"]["ribbon"], false);
    assert_eq!(escaped["table"]["briefing"], Value::Null);
    app.activate("space:oriente", rev);
    assert_eq!(app.table()["table"]["popover"]["space"], "oriente");
    // A click on the map outside the tag closes it too, and changes nothing else.
    app.activate("briefing-ribbon", rev);
    assert_eq!(app.table()["table"]["popover"], Value::Null);
    app.activate("space:camaguey-city", rev);
    let outside = app.table();
    assert_eq!(outside["table"]["choice"]["ribbon"], false);
    assert_eq!(outside["table"]["briefing"], Value::Null);
    assert_eq!(outside["table"]["popover"], Value::Null);
    assert_eq!(outside["observation"], popover["observation"]);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);
    app.activate("space:oriente", rev);
    assert_eq!(app.table()["table"]["popover"]["space"], "oriente");
    app.capture("clash-map-click-closed-tag");
    // Escape closes an open space popover as it closes the tag (#75), deciding nothing.
    app.request(json!({"op":"key","revision":rev,"key":"Escape"}), true);
    app.request(json!({"op":"settle"}), true);
    let escaped = app.table();
    assert_eq!(escaped["table"]["popover"], Value::Null);
    assert_eq!(escaped["observation"], popover["observation"]);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);
    app.capture("clash-escape-closed-popover");
    app.quit();
}

/// Rows of the shown piece popover as one text, for checking previewed facts.
fn popover_text(view: &Value) -> String {
    view["table"]["popover"]["card"]["rows"][0]["lines"]
        .as_array()
        .unwrap_or_else(|| panic!("no piece popover: {}", view["table"]["popover"]))
        .iter()
        .map(|l| l[1].as_str().unwrap().to_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Removal mode's map agrees with the authority: a marker under each 26July group in
/// the state its choices give, and the veil on exactly the spaces holding no 26July
/// piece; no space rule shows.
fn assert_removal_map_agrees(view: &Value) {
    let removal = &view["table"]["removal"];
    let choices = view["observation"]["choices"].as_array().unwrap();
    let mut expected = vec![];
    for piece in removal["pieces"].as_array().unwrap() {
        let supported = piece["choices"].as_array().unwrap().iter().any(|id| {
            choices
                .iter()
                .any(|c| c["id"] == *id && c["supported"] == true)
        });
        let mark = if supported { "removable" } else { "protected" };
        assert_eq!(piece["mark"], mark, "{piece}");
        expected.push(json!({
            "piece": format!("{}:{}", piece["space"].as_str().unwrap(), piece["group"].as_str().unwrap()),
            "file": format!("atlas-piece-{mark}.png"),
        }));
    }
    let mut shown: Vec<Value> = view["table"]["markers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| {
            // Each marker is on screen, under its piece.
            assert!(m["at"].is_array(), "{m}");
            json!({"piece": m["piece"], "file": m["file"]})
        })
        .collect();
    let key = |v: &Value| v["piece"].to_string();
    expected.sort_by_key(key);
    shown.sort_by_key(key);
    assert_eq!(shown, expected);
    let highlights: Vec<&str> = view["table"]["highlights"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h.as_str().unwrap())
        .collect();
    // Since #167 each dimmed space shows its own veil, and nothing else shows.
    let mut veils: Vec<String> = removal["dimmed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| format!("atlas-highlight-veil-{}.png", d.as_str().unwrap()))
        .collect();
    veils.sort();
    assert_eq!(highlights, veils);
}

/// The marks' loop lasts three seconds, 180 steps of the seat's clock: six samples across it.
fn assert_home_base_clearance(app: &mut Native) {
    let view = app.table();
    let at = &view["table"]["markers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|marker| marker["piece"] == "sierra-maestra:base")
        .unwrap()["at"];
    let x = at[0].as_f64().unwrap().round() as u32;
    let y = at[1].as_f64().unwrap().round() as u32;
    let before = image::open(app.root.join("home-before-removal.png"))
        .unwrap()
        .to_rgb8();
    // At Home this horizontal scan crosses the middle of the solid red Base.
    let red = |px| {
        let [r, g, b] = before.get_pixel(px, y).0;
        r > 90 && u16::from(r) > 2 * u16::from(g) && g.abs_diff(b) < 25
    };
    assert!(red(x), "expected the 26July Base at Home");
    let left = (x - 32..x).rev().find(|&px| !red(px)).unwrap();
    let right = (x + 1..x + 32).find(|&px| !red(px)).unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("home-frame.png");
    for sample in 0..6 {
        app.request(json!({"op":"capture","path":path}), true);
        let frame = image::open(&path).unwrap().to_rgb8();
        for side in [x - 28..left, right + 1..x + 29] {
            for half in [y - 24..y - 2, y + 2..y + 25] {
                let mut visible = 0;
                for px in side.clone() {
                    for py in half.clone() {
                        let pixel = frame.get_pixel(px, py);
                        let [r, g, b] = pixel.0;
                        // Paper-coloured ink unique to the corners in this crop.
                        if r > 210
                            && g > 185
                            && r.saturating_sub(b) > 22
                            && pixel != before.get_pixel(px, py)
                        {
                            visible += 1;
                        }
                    }
                }
                assert!(
                    visible >= 2,
                    "Home Base corner lost at sample {sample}, {side:?} × {half:?}: {visible} paper pixels"
                );
            }
        }
        app.advance(30);
    }
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect retained removal-mode captures against art/proposals/issue-66/hf-a-survey-ink-states.jpg"]
fn native_removal_mode_marks_pieces_and_removes_through_the_piece_popover() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-73"));
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("removal-mode-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS").unwrap().into(),
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("removal.json"),
        root,
        step: 0,
        live: false,
    };
    eprintln!("Removal mode evidence: {}", app.root.display());
    app.launch();
    app.choose("terror");
    // A removal waits for the Resource Terror's first space needs (#563).
    for action in ["transfer", "ask:3:1", "authorize:1"] {
        app.choose(action);
    }
    app.choose("remove");
    // Entering: each own group is marked removable; every other space is dimmed.
    let mode = app.table();
    assert_removal_map_agrees(&mode);
    assert_eq!(mode["table"]["markers"].as_array().unwrap().len(), 3);
    assert_eq!(mode["table"]["map_targets"], Value::Null);
    // The panel offers only Done; the removals are on the map.
    let panel: Vec<&str> = mode["table"]["controls"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["choice"] == true)
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert!(panel.iter().all(|c| !c.contains(":remove:")), "{panel:?}");
    assert!(
        panel.iter().any(|c| c.ends_with(":done-removal")),
        "{panel:?}"
    );
    app.capture("removal-mode");

    // Hovering a removable piece opens no popover (#58 story 49); a click opens it.
    let hovered = app.point(&format!("piece:{}", piece("santiago:underground")));
    assert_eq!(hovered["table"]["popover"], Value::Null, "{hovered}");
    let revision = mode["observation"]["revision"].as_u64().unwrap();
    app.activate(
        &format!("piece:{}", piece("santiago:underground")),
        revision,
    );
    let santiago = app.table();
    let card = &santiago["table"]["popover"]["card"];
    assert_eq!(santiago["table"]["popover"]["pinned"], true);
    assert_eq!(card["title"], "26July Guerrilla · Underground");
    assert_eq!(card["stepper"], json!({"value": 1, "max": 2, "count": 2}));
    // Removing 1 before Kidnap: 1 Guerrilla does not exceed 1 Police (R 4.3.3).
    let text = popover_text(&santiago);
    assert!(text.contains("Then unavailable: Kidnap"), "{text}");
    assert!(text.contains("Control: unchanged (Government)."), "{text}");
    assert_popover_placed(&santiago);
    assert!(assert_inline_emblems(&santiago) > 0);
    assert!(
        emblems_in(&santiago, "Control: unchanged (Government).")
            .contains(&"Government".to_owned())
    );
    app.capture("santiago-popover");

    // A quantity greater than one: the stepper chooses the authority's choice for 2.
    app.activate("popover:quantity:plus", revision);
    let two = app.table();
    assert_eq!(two["table"]["popover"]["card"]["stepper"]["value"], 2);
    assert_eq!(
        two["table"]["popover"]["card"]["rows"][0]["button"],
        "Remove 2 Guerrillas"
    );
    assert!(
        popover_text(&two)
            .contains("Santiago de Cuba: 2 Underground 26July Guerrillas return to Available")
    );
    app.capture("santiago-popover-two");
    // Back to 1, and Cancel closes it with nothing decided.
    app.activate("popover:quantity:minus", revision);
    assert_eq!(
        app.table()["table"]["popover"]["card"]["stepper"]["value"],
        1
    );
    let saved = std::fs::read(&app.save).unwrap();
    app.activate("popover:cancel", revision);
    let cancelled = app.table();
    assert_eq!(cancelled["table"]["popover"], Value::Null);
    assert_eq!(cancelled["observation"], mode["observation"]);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);
    // Escape closes a piece popover as Cancel does (#75), deciding nothing.
    app.activate(
        &format!("piece:{}", piece("santiago:underground")),
        revision,
    );
    assert_eq!(app.table()["table"]["popover"]["pinned"], true);
    app.request(json!({"op":"key","revision":revision,"key":"Escape"}), true);
    app.request(json!({"op":"settle"}), true);
    let escaped = app.table();
    assert_eq!(escaped["table"]["popover"], Value::Null);
    assert_eq!(escaped["observation"], mode["observation"]);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);

    // Removing a Santiago Guerrilla: Kidnap becomes unavailable, the mode stays open.
    app.remove("santiago:underground", 1);
    let one = app.table();
    assert_eq!(
        one["observation"]["removal"],
        json!({"Selecting":{"faction":"M26"}})
    );
    assert_eq!(one["observation"]["map_piece_count"], 28);
    assert_eq!(one["table"]["popover"], Value::Null);
    assert_removal_map_agrees(&one);
    app.capture("after-santiago-removal");
    // Restart in removal mode after a removal: the same state, once.
    app.quit();
    app.launch();
    let resumed = app.observe();
    assert_eq!(resumed["observation"], one["observation"]);
    assert_removal_map_agrees(&resumed);

    // Removing the Base: 26July 7 → 6, Sierra Maestra uncontrolled.
    let revision = resumed["observation"]["revision"].as_u64().unwrap();
    app.point(&format!("piece:{}", piece("sierra-maestra:base")));
    app.activate(&format!("piece:{}", piece("sierra-maestra:base")), revision);
    let base = app.table();
    assert_eq!(base["table"]["popover"]["card"]["title"], "26July Base");
    assert_eq!(base["table"]["popover"]["card"]["stepper"], Value::Null);
    let text = popover_text(&base);
    assert!(
        text.contains("Sierra Maestra: 26July Control → none"),
        "{text}"
    );
    assert!(text.contains("26July 7 → 6 (margin -8 → -9)"), "{text}");
    app.capture("base-popover");
    let after = app.activate("popover:commit", revision);
    assert_eq!(after["observation"]["standings"][1]["score"], 6);
    // Sierra Maestra now holds no 26July piece, so it dims.
    assert_removal_map_agrees(&after);
    assert!(
        after["table"]["highlights"]
            .as_array()
            .unwrap()
            .contains(&json!("atlas-highlight-veil-sierra-maestra.png"))
    );
    app.capture("after-base-removal");

    // Done leaves the mode: the markers go and Terror targeting returns.
    app.settled_table();
    app.choose("done-removal");
    let done = app.table();
    assert_eq!(done["observation"]["removal"], Value::Null);
    assert_eq!(done["table"]["removal"], Value::Null);
    assert_eq!(done["table"]["markers"], json!([]));
    assert_map_agrees(&done);
    let kidnap = done["observation"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"].as_str().unwrap().ends_with(":kidnap"))
        .unwrap()
        .clone();
    assert_eq!(kidnap["supported"], false);
    app.capture("done");
    app.quit();

    // The protected piece: after the Kidnap roll owes Santiago's Terror, one of the
    // two may go; the last shows its reason on hover, and a click opens nothing.
    app.save = app.root.join("protected.json");
    app.launch();
    for action in ["terror", "kidnap"] {
        app.choose(action);
    }
    app.roll();
    app.choose("remove");
    let owed = app.table();
    let revision = owed["observation"]["revision"].as_u64().unwrap();
    app.activate(
        &format!("piece:{}", piece("santiago:underground")),
        revision,
    );
    let limited = app.table();
    assert_eq!(
        limited["table"]["popover"]["card"]["stepper"],
        json!({"value": 1, "max": 1, "count": 2})
    );
    assert!(popover_text(&limited).contains("At most 1: the other is protected"));
    let controls: Vec<&str> = limited["table"]["controls"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert!(!controls.contains(&"popover:quantity:plus"), "{controls:?}");
    app.capture("owed-stack-at-most-one");
    let last = app.activate("popover:commit", revision);
    assert_removal_map_agrees(&last);
    let marker = last["table"]["markers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["piece"] == "santiago:underground")
        .unwrap()
        .clone();
    assert_eq!(marker["file"], "atlas-piece-protected.png");
    let tag = app.point(&format!("piece:{}", piece("santiago:underground")));
    assert_eq!(tag["table"]["popover"]["kind"], "protected");
    assert_eq!(
        tag["table"]["popover"]["card"]["title"],
        "Protected · 26July Guerrilla"
    );
    assert!(popover_text(&tag).contains("accepted commitment policy"));
    app.capture("protected-tag");
    let saved = std::fs::read(&app.save).unwrap();
    let revision = last["observation"]["revision"].as_u64().unwrap();
    app.activate(
        &format!("piece:{}", piece("santiago:underground")),
        revision,
    );
    let clicked = app.table();
    assert_eq!(clicked["observation"], last["observation"]);
    assert_eq!(clicked["table"]["popover"], Value::Null);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);
    app.quit();

    // At the owner's aspect, for comparison with the selected design's states.
    app.save = app.root.join("owner-aspect.json");
    app.launch_size("3840x2160");
    app.choose("terror");
    app.capture("home-before-removal");
    // A removal waits for the Resource Terror's first space needs (#563).
    for action in ["transfer", "ask:3:1", "authorize:1"] {
        app.choose(action);
    }
    app.choose("remove");
    let revision = app.table()["observation"]["revision"].as_u64().unwrap();
    app.capture("registration-home");
    assert_home_base_clearance(&mut app);
    // Pan east and south from Home before zooming. This keeps the Base between
    // the fixed side panels as the camera gets closer.
    for (key, taps) in [("KeyD", 19), ("KeyS", 5)] {
        for _ in 0..taps {
            app.request(json!({"op":"key","revision":revision,"key":key}), true);
        }
    }
    app.point("space:sierra-maestra");
    app.request(
        json!({"op":"scroll","revision":revision,"component":"space:sierra-maestra","y":16}),
        true,
    );
    app.advance(120);
    let close = app.point("area:propaganda");
    let at = close["table"]["markers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["piece"] == "sierra-maestra:base")
        .unwrap()["at"]
        .clone();
    let x = at[0].as_f64().unwrap().round() as u32;
    let y = at[1].as_f64().unwrap().round() as u32;
    assert!(
        x > 40 && x < 2880 && y > 140 && y < 1800,
        "Base covered or offscreen: {at}"
    );
    let badge = close["table"]["counts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "count:sierra-maestra M26 Base Ordinary")
        .unwrap();
    assert_eq!(badge["text"], "1");
    let [left, top, right, bottom] = rect_of(&badge["bounds"]);
    let mut prior = None;
    let mut moved = false;
    for sample in 0..6 {
        let name = format!("registration-close-{sample}");
        app.capture(&name);
        let image = image::open(app.root.join(format!("{name}.png"))).unwrap();
        // Sample the left edge of the Base and the interior of its quantity disc.
        // Both regions are on static land. Only the corners should move.
        let corners = image.crop_imm(x - 40, y - 30, 36, 60).to_rgb8();
        let numeral = image
            .crop_imm(
                left.ceil() as u32,
                top.ceil() as u32,
                (right - left).floor() as u32,
                (bottom - top).floor() as u32,
            )
            .to_rgb8();
        if let Some((first, count)) = &prior {
            moved |= first != &corners;
            assert_eq!(&numeral, count, "quantity changed during the removal loop");
        } else {
            prior = Some((corners, numeral));
        }
        app.advance(26);
    }
    assert!(moved, "the removal corners never moved outside the Base");
    app.request(json!({"op":"key","revision":revision,"key":"Home"}), true);
    app.request(json!({"op":"settle"}), true);
    app.activate(
        &format!("piece:{}", piece("santiago:underground")),
        revision,
    );
    let wide = app.table();
    let [left, _, right, _] = rect_of(&wide["table"]["popover"]["bounds"]);
    let scale = (3840f64 / 1920.).min(2160. / 1280.);
    assert!(
        (right - left - 340. * scale).abs() <= 2.,
        "{}",
        wide["table"]["popover"]
    );
    app.capture("removal-popover-3840x2160");
    app.quit();
}
