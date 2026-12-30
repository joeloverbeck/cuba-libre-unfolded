//! The tools of a faction's session, and what each answer of the table tells its model.
//!
//! **An answer has to fit.** Past these lengths a model does not read an answer whole:
//!
//! - Codex 0.180.0 cuts the middle out of one past 48,000 bytes: the 10,000 tokens of 4
//!   bytes that its catalog gives `gpt-6.2-sol`, and a fifth more. Source, `rust-v0.180.0`:
//!   `models-manager/models.json`, and `with_serialization_allowance` in
//!   `utils/output-truncation`, which `core/src/tools/context.rs` applies.
//! - Claude Code puts one past 50,000 characters into a file, which a session here cannot
//!   open. Source: its documentation of MCP output limits, read on 2026-12-28.
//! - Claude Code 2.1.358 cuts the middle out of an *error* past 10,000 characters. Measured
//!   against a fake provider on 2026-12-29: 12,809 characters reached the model as 10,039.
//!
//! On that day both clients gave their models 43,998 bytes whole, in an answer that was no
//! error. The faction's view grows with every action and proclamation of the match. So an
//! answer here holds [`ROOM`] bytes: the position and every choice that can be made, then the
//! newest of what was done and said, and [`EARLIER`] reads the rest. An answer with a view is
//! never an error to the client, whatever its status.

use serde_json::{Map, Value, json};
use std::sync::{Mutex, PoisonError};
use unfolded_agent_players::client::Unanswered;
use unfolded_tool_server::{Answer, Cancelled, Protocol, Tool};

pub const LOOK: &str = "look";
pub const WAIT: &str = "wait";
pub const CHOOSE: &str = "choose";
pub const PUBLISH: &str = "publish";
pub const EARLIER: &str = "earlier";

/// The names of the tools, which every faction's session has.
pub const NAMES: [&str; 5] = [LOOK, WAIT, CHOOSE, PUBLISH, EARLIER];

/// How many bytes of text an answer may hold.
pub const ROOM: usize = 44_000;

/// How much of [`ROOM`] the proclamations may take from the reports.
const SAID: usize = 6_000;

/// What the counts and the names of the two lists take.
const SPARE: usize = 120;

const OVER: &str = "Your part in this match is over. End your turn, and call nothing more.";

pub(super) fn offered() -> Vec<Tool> {
    let tool = |name: &str, held: bool, description: &str, properties: Value| {
        let required: Vec<&String> = properties
            .as_object()
            .into_iter()
            .flatten()
            .map(|it| it.0)
            .collect();
        Tool {
            name: name.to_owned(),
            description: description.to_owned(),
            arguments: json!({
                "type": "object", "required": required, "properties": properties,
                "additionalProperties": false,
            }),
            held,
        }
    };
    let revision =
        json!({"type": "integer", "description": "The `revision` of the view that you act on."});
    vec![
        tool(
            LOOK,
            false,
            "Gives you your faction's brief and the whole position, with every choice it has now.",
            json!({}),
        ),
        tool(
            WAIT,
            true,
            "Waits until the match needs your faction, and gives you the position then. It can take more than an hour, and there is nothing to do meanwhile.",
            json!({}),
        ),
        tool(
            CHOOSE,
            true,
            "Makes one of your faction's choices, then waits until the match needs your faction again. If the choice cannot be made, you are told why and nothing has changed.",
            json!({
                "revision": revision,
                "id": {"type": "string", "description": "The choice's `id`, as the view lists it."},
            }),
        ),
        tool(
            PUBLISH,
            false,
            "Publishes your faction's words to everybody at the table, once on a card, while your faction has a decision. The decision stays open.",
            json!({
                "revision": revision,
                "card": {"type": "integer", "description": "The current card's `number`."},
                "text": {"type": "string", "description": "Your words, 400 characters at most."},
            }),
        ),
        tool(
            EARLIER,
            false,
            "Reads what came before the reports or the proclamations that you were shown.",
            json!({
                "what": {"type": "string", "enum": ["results", "proclamations"]},
                "before": {
                    "type": "integer",
                    "description": "How many came before the ones that you know: the view's `earlier_results` or `earlier_proclamations`."
                },
            }),
        ),
    ]
}

/// A call that can be asked of the table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Call {
    Look,
    Wait,
    Choose {
        revision: u64,
        id: String,
    },
    Publish {
        revision: u64,
        card: u64,
        text: String,
    },
    Earlier {
        what: Past,
        before: usize,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Past {
    Results,
    Proclamations,
}

/// One session's tools: how its calls go to the table, and what comes back.
pub struct Seat {
    /// The secret of the launch, by which the session sits.
    key: String,
    /// How many reports of the match this session has been told of.
    told: Mutex<usize>,
}

impl Seat {
    pub fn new(key: &str) -> Self {
        Self {
            key: key.to_owned(),
            told: Mutex::new(0),
        }
    }
}

impl Protocol for Seat {
    type Call = Call;

    fn join(&self) -> String {
        json!({"op": "sit", "key": self.key}).to_string()
    }

    fn joined(&self, answer: &str) -> Result<String, String> {
        let answer = read(answer);
        let identity = answer["player"].as_str().map(str::to_owned);
        identity.ok_or_else(|| OVER.to_owned())
    }

    fn leave(&self, identity: &str) -> String {
        json!({"op": "leave", "player": identity}).to_string()
    }

    fn call(&self, tool: &str, arguments: &Value) -> Result<Call, String> {
        let number = |name: &str| {
            arguments[name]
                .as_u64()
                .ok_or_else(|| format!("Give `{name}` as a whole number, as the view has it."))
        };
        let text = |name: &str| {
            let text = arguments[name].as_str().map(str::to_owned);
            text.ok_or_else(|| format!("Give `{name}` as text."))
        };
        Ok(match tool {
            LOOK => Call::Look,
            WAIT => Call::Wait,
            CHOOSE => Call::Choose {
                revision: number("revision")?,
                id: text("id")?,
            },
            PUBLISH => Call::Publish {
                revision: number("revision")?,
                card: number("card")?,
                text: text("text")?,
            },
            EARLIER => Call::Earlier {
                what: match arguments["what"].as_str() {
                    Some("results") => Past::Results,
                    Some("proclamations") => Past::Proclamations,
                    _ => return Err("`what` is \"results\" or \"proclamations\".".to_owned()),
                },
                before: usize::try_from(number("before")?).unwrap_or(usize::MAX),
            },
            _ => return Err(format!("There is no tool {tool}.")),
        })
    }

    fn request(&self, call: &Call, identity: &str) -> String {
        match call {
            Call::Look | Call::Earlier { .. } => json!({"op": "observe", "player": identity}),
            Call::Wait => json!({"op": "wait", "player": identity}),
            Call::Choose { revision, id } => json!({
                "op": "choose", "player": identity, "revision": revision, "id": id, "wait": true,
            }),
            Call::Publish {
                revision,
                card,
                text,
            } => json!({
                "op": "publish", "player": identity, "revision": revision, "card": card,
                "text": text,
            }),
        }
        .to_string()
    }

    fn answer(&self, call: &Call, answer: &str) -> Answer {
        let mut answer = read(answer);
        let status = answer["status"].as_str().unwrap_or_default().to_owned();
        if status == "closed" {
            let reason = answer["reason"].as_str().unwrap_or_default();
            return Answer::Refused(format!("{reason} {OVER}").trim().to_owned());
        }
        let Some(view) = answer.get_mut("view").map(Value::take) else {
            // Its error names the identity, which is the table's and no word for the model.
            return match status.as_str() {
                "replaced" => {
                    Answer::Refused("A newer call of yours took this one's place.".into())
                }
                _ => Answer::Unseated(OVER.to_owned()),
            };
        };
        let mut said = Map::new();
        for field in ["status", "error", "reason", "choice", "released", "brief"] {
            if let Some(value) = answer.get_mut(field).filter(|value| !value.is_null()) {
                said.insert(field.to_owned(), value.take());
            }
        }
        let words = if let Call::Earlier { what, before } = call {
            said.remove("brief");
            earlier(said, view, *what, *before)
        } else {
            let mut told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
            let known = match call {
                Call::Look => 0,
                // The last one told may have been in progress.
                _ => told.saturating_sub(1),
            };
            *told = view["results"].as_array().map_or(0, Vec::len);
            shown(said, view, known)
        };
        Answer::Told(words)
    }

    fn unanswered(&self, _: &Unanswered<Cancelled>) -> String {
        format!("The table has closed. {OVER}")
    }
}

fn read(answer: &str) -> Value {
    serde_json::from_str(answer).unwrap_or_default()
}

fn list(value: &mut Value) -> Vec<Value> {
    match value.take() {
        Value::Array(list) => list,
        _ => Vec::new(),
    }
}

/// The words of an answer with the view: whole but for the reports before `known` and what
/// does not fit.
fn shown(mut said: Map<String, Value>, mut view: Value, known: usize) -> String {
    let results = list(&mut view["results"]);
    let published = list(&mut view["proclamations"]["published"]);
    said.insert("view".into(), view);
    let mut said = Value::Object(said);
    prune(&mut said);
    shorten(&mut said);
    let mut room = ROOM.saturating_sub(said.to_string().len() + SPARE);
    let from = newest(&published, 0, room.min(SAID));
    room -= size(&published[from..]).min(room);
    put(
        &mut said["view"]["proclamations"],
        "published",
        "earlier_proclamations",
        published,
        from,
    );
    let from = newest(&results, known, room);
    put(
        &mut said["view"],
        "results",
        "earlier_results",
        results,
        from,
    );
    said.to_string()
}

/// Shorten the choices of an answer that is too long without its history, as far as it
/// needs. What it says twice goes first, which loses nothing:
///
/// - A choice whose preview ends the same choices, or has the same notes, as an earlier one's
///   names that one instead; the same for a refused choice with the same explanation.
/// - A `remove` choice's row of what it removes goes, since its `on_commit` has it in words.
/// - A playable `remove` choice's repeated explanation goes, since its `on_commit` already
///   states its removal and Cash movement in words.
///
/// Then the refused choices' details go, then the refused ones, then the previews of those
/// that can be made, and last their explanations. A choice that can be made always stays,
/// with its id, label and rule. `shortened` in the view says what went, since a field that is
/// just missing means that there is none.
///
/// Measured in the random matches of `tests/integration/launched_agent.rs`, 2026-12-29: an
/// answer that offered 55 removals took 47,147 bytes with their rows and 41,962 without. Only
/// a look at so many lost anything, since it has the brief as well.
fn shorten(said: &mut Value) {
    const DETAILS: [&str; 4] = ["preview", "site", "remedies", "accompanies"];
    let refused = |choice: &Value| choice["supported"] == false;
    let decides = said["view"]["decision"]["yours"] == true;
    let briefed = decides && said.get("brief").is_some();
    let mut twice = None;
    let mut stripped_remove_explanation = false;
    let mut lost: Vec<String> = Vec::new();
    for step in 0..7 {
        if said.to_string().len() + SPARE <= ROOM {
            return;
        }
        let Some(Value::Array(choices)) = said.pointer_mut("/view/choices") else {
            return;
        };
        match step {
            0 => name_repeats(choices),
            1 => twice = leave_to_words(choices),
            2 => {
                if let Some(note) = leave_explanation_to_words(choices) {
                    twice = Some(note);
                    stripped_remove_explanation = true;
                }
            }
            3 if choices.iter().any(refused) => {
                without(choices.iter_mut().filter(|it| refused(it)), &DETAILS);
                lost.push(format!(
                    "The refused choices are shown without {}.",
                    DETAILS.join(", ")
                ));
            }
            4 if choices.iter().any(refused) => {
                let offered = choices.len();
                choices.retain(|it| !refused(it));
                let left_out = offered - choices.len();
                lost = vec![format!("{left_out} refused choices are not shown.")];
            }
            5 if choices.iter().any(|it| !it["preview"].is_null()) => {
                without(choices.iter_mut(), &["preview"]);
                twice = None;
                lost.push("The choices are shown without their preview.".into());
                if stripped_remove_explanation {
                    lost.push(
                        "Playable `remove` choices are shown without their explanation.".into(),
                    );
                }
            }
            6 => {
                without(choices.iter_mut(), &["explanation"]);
                lost.retain(|line| !line.contains("without their explanation."));
                lost.push("The choices are shown without their explanation.".into());
            }
            _ => {}
        }
        // The host refuses a wait for a decision that the session was told of, with the view.
        let whole = "Call `wait` to read more of them: its answer has no brief.";
        let whole = (briefed && !lost.is_empty()).then_some(whole);
        let told: Vec<&str> = twice
            .into_iter()
            .chain(lost.iter().map(String::as_str))
            .collect();
        let told: Vec<&str> = told.into_iter().chain(whole).collect();
        if !told.is_empty() {
            said["view"]["shortened"] = json!(told);
        }
    }
}

/// Take the row of the removed piece out of each `remove` choice's preview, whose `on_commit`
/// has it in words, and say so if there are any.
fn leave_to_words(choices: &mut [Value]) -> Option<&'static str> {
    let mut any = false;
    for choice in choices {
        let id = choice["id"].as_str().unwrap_or_default();
        let removes =
            matches!(id.split_once(':'), Some((_, action)) if action.starts_with("remove:"));
        let Some(Value::Object(preview)) = choice.get_mut("preview") else {
            continue;
        };
        let words = preview.get("on_commit").map(Value::to_string);
        if removes && words.is_some_and(|it| it.contains(" to Available")) {
            any |= preview.remove("removed").is_some();
        }
    }
    any.then_some("What a `remove` choice removes stands in its `on_commit` alone.")
}

/// Take the repeated explanation out of each playable `remove` choice whose `on_commit`
/// already states its removal and Cash movement in words.
fn leave_explanation_to_words(choices: &mut [Value]) -> Option<&'static str> {
    let mut any = false;
    for choice in choices {
        if choice["supported"] != true {
            continue;
        }
        let id = choice["id"].as_str().unwrap_or_default();
        let removes =
            matches!(id.split_once(':'), Some((_, action)) if action.starts_with("remove:"));
        let words = choice.pointer("/preview/on_commit").map(Value::to_string);
        if removes
            && words.is_some_and(|it| it.contains(" to Available"))
            && let Some(fields) = choice.as_object_mut()
        {
            any |= fields.remove("explanation").is_some();
        }
    }
    any.then_some("What a `remove` choice removes and explains stands in its `on_commit` alone.")
}

/// Take `fields` out of each of `choices`.
fn without<'a>(choices: impl Iterator<Item = &'a mut Value>, fields: &[&str]) {
    for choice in choices.filter_map(Value::as_object_mut) {
        choice.retain(|name, _| !fields.contains(&name.as_str()));
    }
}

/// Have each choice that ends the same choices or carries the same preview notes as an earlier
/// one name that one instead of listing them again, and likewise for identical refused
/// explanations.
fn name_repeats(choices: &mut [Value]) {
    let mut ends_listed: Vec<(Value, String)> = Vec::new();
    let mut notes_listed: Vec<((Value, Option<Value>), String)> = Vec::new();
    let mut refused_listed: Vec<(String, String)> = Vec::new();
    for choice in choices.iter_mut() {
        let id = choice["id"].as_str().unwrap_or_default().to_owned();
        if choice["supported"] == false {
            if let Some(why) = choice["explanation"].as_str().map(str::to_owned) {
                match refused_listed.iter().find(|(known, _)| *known == why) {
                    Some((_, first)) => {
                        choice["explanation"] = json!(format!("The same as in {first}"));
                    }
                    None => refused_listed.push((why, id)),
                }
            }
            continue;
        }
        if choice["supported"] != true {
            continue;
        }
        let Some(preview) = choice.get_mut("preview").and_then(Value::as_object_mut) else {
            continue;
        };
        if let Some(ends) = preview.get_mut("unavailable") {
            match ends_listed.iter().find(|(known, _)| known == ends) {
                Some((_, first)) => *ends = json!(format!("The same as in {first}")),
                None => ends_listed.push((ends.clone(), id.clone())),
            }
        }
        if let Some(notes) = preview.get("notes").cloned() {
            let key = (notes, preview.get("note_kinds").cloned());
            match notes_listed.iter().find(|(known, _)| *known == key) {
                Some((_, first)) => {
                    preview.insert("notes".into(), json!(format!("The same as in {first}")));
                    preview.remove("note_kinds");
                }
                None => notes_listed.push((key, id)),
            }
        }
    }
}

/// The words of an answer with what came before `before` of the reports or proclamations.
fn earlier(said: Map<String, Value>, mut view: Value, what: Past, before: usize) -> String {
    let (mut all, name, count) = match what {
        Past::Results => (list(&mut view["results"]), "results", "earlier_results"),
        Past::Proclamations => (
            list(&mut view["proclamations"]["published"]),
            "proclamations",
            "earlier_proclamations",
        ),
    };
    all.truncate(before);
    let mut said = Value::Object(said);
    prune(&mut said);
    let room = ROOM.saturating_sub(said.to_string().len() + SPARE);
    let from = newest(&all, 0, room);
    put(&mut said, name, count, all, from);
    said.to_string()
}

/// Put the items of `all` from `from` on into `into`, and how many came before them.
fn put(into: &mut Value, name: &str, count: &str, mut all: Vec<Value>, from: usize) {
    let mut kept = Value::Array(all.split_off(from));
    prune(&mut kept);
    into[name] = kept;
    into[count] = json!(from);
}

/// Where the newest items of `all` begin that fit in `room` bytes, and not before `known`.
fn newest(all: &[Value], known: usize, room: usize) -> usize {
    let mut from = all.len();
    let mut left = room;
    while from > known.min(all.len()) {
        let next = size(&all[from - 1..from]);
        if next > left {
            break;
        }
        left -= next;
        from -= 1;
    }
    from
}

/// How many bytes these items take in a list.
fn size(items: &[Value]) -> usize {
    items.iter().map(|item| item.to_string().len() + 1).sum()
}

/// Leave out every field that is null or empty, however deep.
fn prune(value: &mut Value) {
    match value {
        Value::Object(fields) => {
            fields.values_mut().for_each(prune);
            fields.retain(|_, field| match field {
                Value::Null => false,
                Value::Array(list) => !list.is_empty(),
                Value::Object(fields) => !fields.is_empty(),
                Value::String(text) => !text.is_empty(),
                _ => true,
            });
        }
        Value::Array(items) => items.iter_mut().for_each(prune),
        _ => {}
    }
}
