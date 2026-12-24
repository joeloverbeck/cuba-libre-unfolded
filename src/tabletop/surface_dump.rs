//! The seat-visible text of every explored state, written as JSON lines for
//! `cuba-dev surface-diff` (#517). A parity claim, that a change left the text a seat reads
//! unchanged, compares this dump at the base and at the candidate. When to cite it and how to
//! produce both dumps: `docs/agents/library-tests.md`, "Seat-text parity".
//!
//! The states are those of `explore::all_explored()` plus a bounded breadth-first walk of cards
//! 18 to 22 (`later_cards`), as #508's probe covered. Each line is
//! `{"key", "label", "record"}`, or `{"key", "label", "same_as"}` naming an earlier line whose
//! record is identical. `key` is a digest of `explore::key`, so it pairs states across
//! revisions while `Game`'s serialized form is unchanged. `label` only names the state for a
//! reader and is never compared.
//!
//! There is one line per distinct (key, record), not one per state. A state reached again
//! with a record already written under its key writes no line. A state whose key is already
//! written with a different record is written under `KEY/2`, `KEY/3`…, in the order such
//! records are first met (`Keys`); a later state with one of those records reuses its key.
//!
//! The record carries, by the choice's action (its id without the revision):
//! - `choices`: label, supported, explanation, rule, rule notes and preview notes, each note
//!   with its kind, and remedies (#525 review K7);
//! - `briefings`: the decision panel's option briefings;
//! - `tags`: each choice's execution step tag, and `held`: the tags of held steps that offer
//!   no choice of their own action;
//! - `popovers`: each space popover with sited choices, unselected and per choice;
//!   `pieces`: the piece popovers of removal mode, per quantity and selection;
//! - `panel`, `subtitle_note` and `column`: the decision panel's and the column's lines. The
//!   panel keeps each line's name, kind and words and each list's items, without layout
//!   coordinates.
//!
//! The match's revision is removed throughout (`normalize`), since `explore::key` ignores it.
//!
//! Without `CUBA_SURFACE_DUMP` the test returns at once, so `scripts/check` does no work for
//! it. It is not `#[ignore]`d: an ignored library test is a native regression to
//! `scripts/native` and to `scripts/check`'s catalogue check. With the variable set, it writes
//! only to the new file the variable names, and refuses an empty value or an existing file.
// The discovery test loads the same file. A copy of its own keeps this file self-contained,
// so it can be copied onto a revision from before it existed.
#[allow(clippy::duplicate_mod)]
#[path = "../../tests/support/explore.rs"]
mod explore;
use super::{Interface, briefing, choice, execution, popover};
use crate::{Attack, Choice, Faction, Game, Observation, Operation, TransferChoice};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    io::Write as _,
};

/// The environment variable naming the dump's output file.
const OUTPUT: &str = "CUBA_SURFACE_DUMP";

/// The preview notes, each its words and kind. Before #508's merge (`1c745ef8`) a note was
/// its words alone and had no kind; a dump copied onto such a revision maps each note to
/// `json!({"text": note})` here.
fn preview_notes(choice: &Choice) -> Option<Vec<Value>> {
    let preview = choice.preview.as_ref()?;
    Some(
        preview
            .notes
            .iter()
            .map(|note| json!({"text": note.text, "kind": note.kind}))
            .collect(),
    )
}

/// A panel line as a seat reads it: its name, kind and words, without its place.
fn panel_line(line: &choice::PanelLine) -> Value {
    json!({"name": line.name, "kind": line.kind, "words": line.words})
}

/// The decision panel's lines and lists as a seat reads them. Layout coordinates (each
/// line's and list's top, the column's bottom) are left out, so a layout-only change does
/// not read as a text change.
fn panel(view: &Observation) -> Value {
    let text = choice::panel_lines(view);
    json!({
        "lines": text.lines.iter().map(panel_line).collect::<Vec<_>>(),
        "lists": text.lists.iter().map(|list| json!({
            "kind": list.kind,
            "items": list.items.iter().map(panel_line).collect::<Vec<_>>(),
            "said": list.said,
            "before": list.before,
            "commit": list.commit,
        })).collect::<Vec<_>>(),
    })
}

/// The choice's rule citation. Revisions before #508's merge have none; a dump copied onto
/// one returns `Value::Null` here.
fn rule(choice: &Choice) -> Value {
    json!(choice.rule)
}

/// Inserts `value` under `name`, or under `name (2)`, `name (3)`… when a state lists the
/// name twice, so that no entry hides another.
fn insert(map: &mut Map<String, Value>, name: &str, value: Value) {
    let mut entry = name.to_owned();
    let mut nth = 1;
    while map.contains_key(&entry) {
        nth += 1;
        entry = format!("{name} ({nth})");
    }
    map.insert(entry, value);
}

fn to_value(value: impl serde::Serialize) -> Value {
    serde_json::to_value(value).expect("seat text serializes")
}

/// What a seat reads in `view`.
fn record(view: &Observation) -> Value {
    let ui = Interface::default();
    let mut record = Map::new();
    let mut choices = Map::new();
    for c in &view.choices {
        let fields = json!({
            "label": c.label,
            "supported": c.supported,
            "explanation": c.explanation,
            "rule": rule(c),
            "rule_notes": c.rule_notes,
            "notes": preview_notes(c),
            "remedies": c.remedies,
        });
        insert(&mut choices, c.action(), fields);
    }
    record.insert("choices".into(), choices.into());

    let mut briefings = Map::new();
    if execution::decision_panel(view) && choice::uses_briefing_tag(view) {
        for (option, _) in choice::panel_rows(view, &Interface::default()) {
            let action = option.action();
            if let Some(b) = briefing::content(view, action) {
                insert(&mut briefings, action, to_value(b));
            }
        }
    }
    record.insert("briefings".into(), briefings.into());

    let mut tags = Map::new();
    for c in &view.choices {
        if let Some(tag) = execution::tag(view, &ui, c.action()) {
            insert(&mut tags, c.action(), to_value(tag));
        }
    }
    record.insert("tags".into(), tags.into());
    // A held step lists no choice of its own action, yet its tag still briefs it.
    let mut held = Map::new();
    for step in ["kidnap", "transfer", "remove", "end-terror"] {
        if view.choices.iter().any(|c| c.action() == step) {
            continue;
        }
        if let Some(tag) = execution::tag(view, &ui, step) {
            insert(&mut held, step, to_value(tag));
        }
    }
    record.insert("held".into(), held.into());

    let mut popovers = Map::new();
    for space in &view.spaces {
        let here: Vec<&str> = view
            .choices
            .iter()
            .filter(|c| c.space() == Some(space.id.as_str()))
            .map(Choice::action)
            .collect();
        if here.is_empty() {
            continue;
        }
        for selected in std::iter::once(None).chain(here.into_iter().map(Some)) {
            if let Some(card) = popover::content(view, &space.id, selected) {
                let name = format!("{} sel={}", space.id, selected.unwrap_or("-"));
                insert(&mut popovers, &name, to_value(card));
            }
        }
    }
    record.insert("popovers".into(), popovers.into());

    let mut pieces = Map::new();
    if let Some(targets) = crate::targets::removal_targets(view) {
        for target in &targets.pieces {
            let selections: Vec<Option<&str>> = std::iter::once(None)
                .chain(target.choices.iter().filter_map(|id| {
                    view.choices
                        .iter()
                        .find(|c| &c.id == id)
                        .map(|c| Some(c.action()))
                }))
                .collect();
            for quantity in 1..=target.count.max(1) {
                for selected in &selections {
                    if let Some(card) = popover::piece_content(view, target, quantity, *selected) {
                        let name = format!(
                            "{}:{} q={quantity} sel={}",
                            target.space,
                            target.group,
                            selected.unwrap_or("-")
                        );
                        insert(&mut pieces, &name, to_value(card));
                    }
                }
            }
        }
    }
    record.insert("pieces".into(), pieces.into());

    if execution::decision_panel(view) {
        record.insert("panel".into(), panel(view));
        record.insert(
            "subtitle_note".into(),
            to_value(choice::subtitle_note(view)),
        );
    }
    record.insert("column".into(), to_value(execution::lines(view)));
    let mut record = Value::from(record);
    normalize(&mut record);
    record
}

/// Walks toward `card` by preferring choices that end the current decision.
fn hurry(mut game: Game, card: u8) -> Option<Game> {
    let rank = |a: &str| {
        if a == "advance-card" {
            0
        } else if a.ends_with("pass") {
            1
        } else if a.starts_with("end-") || a.contains("finish") || a.starts_with("done") {
            2
        } else {
            3
        }
    };
    for _ in 0..80 {
        let view = game.observe();
        if view.current_card == card {
            return Some(game);
        }
        let c = view
            .choices
            .iter()
            .filter(|c| c.supported)
            .min_by_key(|c| rank(c.action()))?;
        game.submit(c.owner, view.revision, &c.id).ok()?;
    }
    None
}

/// Breadth-first states on each card from 18 to 22, at most `CAP` per card, starting from the
/// explored graph's card-18 states that offer a supported choice and carrying a spread of each
/// card's states to the next. Transfers above 1 are skipped. This is #508's probe's walk, except
/// for that condition: many explored card-18 states stop at the card's opening (#545), and a
/// walk that took the first twelve of them reached no later card (#560's retrospective).
fn later_cards() -> Vec<(u8, Game)> {
    const CAP: usize = 3000;
    const CARRY: usize = 12;
    let shown = |game: &Game| serde_json::to_string(&game.observe()).unwrap();
    let plays_on = |view: &Observation| view.choices.iter().any(|c| c.supported);
    let mut first = HashSet::new();
    let mut starts: Vec<Game> = explore::explored()
        .iter()
        .flat_map(|e| e.nodes.iter())
        .filter(|n| {
            let view = n.game.observe();
            view.current_card == 18 && plays_on(&view)
        })
        .filter(|n| first.insert(shown(&n.game)))
        .map(|n| n.game.clone())
        .take(CARRY)
        .collect();
    let mut found = vec![];
    let mut seen = HashSet::new();
    for card in 18u8..=22 {
        let mut queue: VecDeque<Game> = starts.drain(..).collect();
        let mut on_card = 0;
        while let Some(game) = queue.pop_front() {
            if !seen.insert(shown(&game)) {
                continue;
            }
            let view = game.observe();
            if view.current_card != card {
                if view.current_card == card + 1 && starts.len() < CARRY {
                    starts.push(game);
                }
                continue;
            }
            on_card += 1;
            if on_card > CAP {
                continue;
            }
            for c in view.choices.iter().filter(|c| c.supported) {
                if c.transfer().is_some_and(|t| t.amount() > 1) {
                    continue;
                }
                let mut after = game.clone();
                if after.submit(c.owner, view.revision, &c.id).is_ok() {
                    queue.push_back(after);
                }
            }
            found.push((card, game));
        }
        let on_this: Vec<&Game> = found
            .iter()
            .filter(|(c, _)| *c == card)
            .map(|(_, g)| g)
            .collect();
        assert!(
            on_this.iter().any(|g| plays_on(&g.observe())),
            "the walk reached no state with a supported choice on card {card}"
        );
        let stride = (on_this.len() / CARRY).max(1);
        for g in on_this.iter().step_by(stride) {
            if starts.len() >= 2 * CARRY {
                break;
            }
            if let Some(next) = hurry((*g).clone(), card + 1) {
                starts.push(next);
            }
        }
        // States of the next card already seen as successors start it.
        for g in &starts {
            seen.remove(&shown(g));
        }
    }
    found
}

/// A choice id's revision prefix at the start of `text`, such as `9:` in `9:resolve-shaded`.
fn revision_prefix(text: &str) -> usize {
    let digits = text.len() - text.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let id = text[digits..].strip_prefix(':');
    if digits > 0 && id.is_some_and(|id| id.starts_with(|c: char| c.is_ascii_lowercase())) {
        digits + 1
    } else {
        0
    }
}

/// `text` without the revisions of the choice ids it starts with or quotes (`9:resolve-shaded`
/// and `"9:resolve-shaded"` lose `9:`).
fn without_revisions(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = &text[revision_prefix(text)..];
    while let Some(quote) = rest.find('"') {
        out.push_str(&rest[..=quote]);
        rest = &rest[quote + 1..];
        rest = &rest[revision_prefix(rest)..];
    }
    out.push_str(rest);
    out
}

/// The record without the match's revision: no numeric `revision` member and no choice id's
/// revision, so that one decision reached at two revisions reads the same.
fn normalize(value: &mut Value) {
    match value {
        Value::Object(members) => {
            if members.get("revision").is_some_and(Value::is_number) {
                members.remove("revision");
            }
            members.values_mut().for_each(normalize);
        }
        Value::Array(items) => items.iter_mut().for_each(normalize),
        Value::String(text) => *text = without_revisions(text),
        _ => {}
    }
}

#[test]
fn records_lose_the_revision_and_choice_ids_their_revision() {
    let mut record = json!({
        "commit": {"revision": 9, "choice": "9:assault:camaguey-city:none"},
        "panel": r#"commit: Some("12:resolve-shaded"), name: "17", at: "3: x""#,
        "rows": ["3: x", "Card 17", {"revision": "kept"}],
    });
    normalize(&mut record);
    assert_eq!(
        record,
        json!({
            "commit": {"choice": "assault:camaguey-city:none"},
            "panel": r#"commit: Some("resolve-shaded"), name: "17", at: "3: x""#,
            "rows": ["3: x", "Card 17", {"revision": "kept"}],
        })
    );
}

/// The key each written record has: a state's key for its first record, then `KEY/2`,
/// `KEY/3`… for each different record met under the same key. A record identical to one
/// already written under the key reuses that record's key and writes no line.
#[derive(Default)]
struct Keys(HashMap<String, Vec<[u8; 32]>>);

impl Keys {
    /// The key to write `digest` under, or `None` when it is already written under `key`.
    fn assign(&mut self, key: &str, digest: [u8; 32]) -> Option<String> {
        let written = self.0.entry(key.to_owned()).or_default();
        if written.contains(&digest) {
            return None;
        }
        written.push(digest);
        Some(match written.len() {
            1 => key.to_owned(),
            n => format!("{key}/{n}"),
        })
    }
}

#[test]
fn a_repeated_record_reuses_the_key_it_was_first_written_under() {
    let mut keys = Keys::default();
    let (a, b, c) = ([1; 32], [2; 32], [3; 32]);
    assert_eq!(keys.assign("k", a).as_deref(), Some("k"));
    assert_eq!(keys.assign("k", b).as_deref(), Some("k/2"));
    assert_eq!(keys.assign("k", a), None);
    assert_eq!(keys.assign("k", b), None);
    assert_eq!(keys.assign("k", c).as_deref(), Some("k/3"));
    assert_eq!(keys.assign("other", b).as_deref(), Some("other"));
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Writes the seat-surface dump to `$CUBA_SURFACE_DUMP` for `cuba-dev surface-diff`, and
/// does nothing without it.
#[test]
fn dump_seat_surface() {
    let Some(path) = std::env::var_os(OUTPUT) else {
        return;
    };
    assert!(
        !path.is_empty(),
        "{OUTPUT} must name the dump's output file, under local/verification/"
    );
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap_or_else(|e| panic!("{OUTPUT}={}: {e}", path.display()));
    let mut out = std::io::BufWriter::new(file);

    let later = later_cards();
    let mut states: Vec<(String, &Game)> = vec![];
    for explored in explore::all_explored() {
        for (i, node) in explored.nodes.iter().enumerate() {
            states.push((format!("{} #{i}", explored.start), &node.game));
        }
    }
    for (i, (card, game)) in later.iter().enumerate() {
        states.push((format!("card {card} walk #{i}"), game));
    }

    // The records written under each key, and the first key of each record.
    let mut keys = Keys::default();
    let mut records: HashMap<[u8; 32], String> = HashMap::new();
    let (mut lines, mut repeated, mut renamed) = (0usize, 0usize, 0usize);
    // In chunks, so the records held at once stay bounded.
    for chunk in states.chunks(4096) {
        let dumped = explore::parallel(chunk, |_, (start, game)| {
            let view = game.observe();
            let key = hex(&Sha256::digest(explore::key(game))[..16]);
            let label = format!(
                "card {}, {:?} to act, {start}",
                view.current_card, view.owner
            );
            let record = serde_json::to_string(&record(&view)).unwrap();
            (key, label, record)
        });
        for (state, label, record) in dumped {
            let digest: [u8; 32] = Sha256::digest(&record).into();
            // The same decision can show different text: each record keeps a key of its own.
            let Some(key) = keys.assign(&state, digest) else {
                repeated += 1;
                continue;
            };
            if key != state {
                renamed += 1;
            }
            let line = match records.get(&digest) {
                Some(first) => json!({"key": key, "label": label, "same_as": first}),
                None => {
                    records.insert(digest, key.clone());
                    let record: Value = serde_json::from_str(&record).unwrap();
                    json!({"key": key, "label": label, "record": record})
                }
            };
            serde_json::to_writer(&mut out, &line).unwrap();
            out.write_all(b"\n").unwrap();
            lines += 1;
        }
    }
    out.flush().unwrap();
    eprintln!(
        "surface dump: {} states, {lines} keys ({} distinct records), {repeated} repeated \
         states skipped, {renamed} keys renamed for differing text",
        states.len(),
        records.len()
    );
}
