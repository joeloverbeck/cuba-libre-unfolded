//! What a settled reply's `table` says that the panel, an open briefing tag and an open popover
//! draw, as lines to read (docs/agents/seat.md, "What the table reports").

use anyhow::{Context, Result};
use serde_json::Value;

struct Part {
    name: String,
    words: Option<String>,
    /// The part's top and left edges.
    place: [f64; 2],
}

fn parts(table: &Value, list: &str) -> Result<Vec<Part>> {
    let parts = table.pointer(list).and_then(Value::as_array);
    let parts = parts.with_context(|| format!("the reply holds no `table{list}`"))?;
    Ok(parts
        .iter()
        .map(|part| {
            let edge = |at: usize| part["bounds"][at].as_f64().unwrap_or(f64::MAX);
            let name = part["part"].as_str().unwrap_or("?");
            let words = part["text"].as_str().filter(|words| !words.is_empty());
            // The words of a chip and of a tab are drawn on a node without a part.
            let named = ["briefing-chip:", "briefing-tab:"];
            let named = named.iter().find_map(|kind| name.strip_prefix(kind));
            Part {
                name: name.to_owned(),
                words: words.or(named).map(str::to_owned),
                place: [edge(1), edge(0)],
            }
        })
        .collect())
}

/// Each drawn part of the panel by name and words, from the top, then the briefing tag's and
/// the popover's, each if one is open.
pub(super) fn surfaces(table: &Value) -> Result<String> {
    // The tag's parts stand among the panel's. The ribbon, which reopens it, is the panel's.
    let is_tag = |name: &str| {
        name == "briefing" || name.starts_with("briefing-") && name != "briefing-ribbon"
    };
    let (tag, mut panel): (Vec<_>, Vec<_>) = parts(table, "/choice_parts")?
        .into_iter()
        .partition(|part| is_tag(&part.name));
    // The panel's foot while an agent's faction decides.
    let seats = parts(table, "/seat_cards/parts")?;
    panel.extend(
        seats
            .into_iter()
            .filter(|part| part.name.starts_with("seat-strip")),
    );
    // A die on the panel stands apart too, with the title and the result about it.
    if !table["die"].is_null() {
        panel.extend(parts(table, "/die/text")?);
    }
    let mut text = section("panel", vec![], panel);
    if !tag.is_empty() {
        text += &section("briefing tag", vec![], tag);
    }
    let popover = &table["popover"];
    if !popover.is_null() {
        text += &self::popover(popover)?;
    }
    Ok(text)
}

/// A paid Rally's popover, for one, draws "No legal exchange here.", which no reply holds.
const POPOVER_NOTE: &str = "  (a caption that the reply lacks stands in table.png alone)\n";

/// The popover's card first, about as it is drawn: the parts can lack the words of its title and
/// of a row that is not chosen. Then the parts whose words the card lacks.
fn popover(popover: &Value) -> Result<String> {
    let mut card = vec![];
    leaves(&popover["card"], "", &mut card);
    let plain = |words: &str| words.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut parts = parts(popover, "/parts")?;
    parts.retain(|part| {
        let Some(words) = part.words.as_deref().map(plain) else {
            return false;
        };
        !card.iter().any(|(_, said)| plain(said).contains(&words))
    });
    let name = |field: &str| popover[field].as_str().unwrap_or("?").to_owned();
    let title = format!("popover of {} ({})", name("space"), name("kind"));
    Ok(section(&title, card, parts) + POPOVER_NOTE)
}

/// Every text and number of a popover's card, and each field that is true, by its place there.
/// Left out are `LEFT_OUT` and what the popover's title already says. A field that is new to this
/// is printed.
fn leaves(value: &Value, place: &str, found: &mut Vec<(String, String)>) {
    // What a row and its stepper press, whose popover it is, and at which revision.
    const LEFT_OUT: [&str; 5] = ["choice", "minus", "plus", "owner", "revision"];
    let leaf = |value: &Value| match value {
        Value::String(words) if !words.is_empty() => Some(words.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(true) => Some("true".into()),
        _ => None,
    };
    match value {
        Value::Object(fields) => {
            let mut fields: Vec<_> = fields.iter().collect();
            fields.sort_by_key(|(field, _)| rank(field));
            for (field, value) in fields {
                let own = place.is_empty() && matches!(field.as_str(), "kind" | "space");
                if !own && !LEFT_OUT.contains(&field.as_str()) {
                    let dot = if place.is_empty() { "" } else { "." };
                    leaves(value, &format!("{place}{dot}{field}"), found);
                }
            }
        }
        Value::Array(items) => match items.iter().map(leaf).collect::<Option<Vec<_>>>() {
            Some(row) if !row.is_empty() => found.push((place.to_owned(), row.join(" · "))),
            _ => {
                for (at, item) in items.iter().enumerate() {
                    leaves(item, &format!("{place}[{at}]"), found);
                }
            }
        },
        _ => found.extend(leaf(value).map(|words| (place.to_owned(), words))),
    }
}

/// Where a field of the card stands beside its neighbours: the reply gives them by name.
fn rank(field: &str) -> usize {
    const FIRST: [&str; 9] = [
        "title", "subtitle", "stepper", "head", "kind", "mark", "chosen", "lines", "rows",
    ];
    const LAST: [&str; 5] = ["remedies", "no_remedy", "button", "cancel", "footer"];
    let at = |fields: &[&str]| fields.iter().position(|known| *known == field);
    at(&FIRST).unwrap_or_else(|| FIRST.len() + at(&LAST).map_or(0, |last| last + 1))
}

/// `lines`, then the parts with words from the top, then the names of those without.
fn section(title: &str, lines: Vec<(String, String)>, mut parts: Vec<Part>) -> String {
    let by_place = |a: &Part, b: &Part| {
        a.place[0]
            .total_cmp(&b.place[0])
            .then(a.place[1].total_cmp(&b.place[1]))
    };
    parts.sort_by(by_place);
    let mut lines = lines;
    let mut wordless = vec![];
    for part in parts {
        match part.words {
            Some(words) => lines.push((part.name, words)),
            None => wordless.push(part.name),
        }
    }
    let width = lines
        .iter()
        .map(|(name, _)| name.chars().count())
        .max()
        .unwrap_or_default();
    let mut text = format!("{title}:\n");
    for (name, words) in lines {
        // One line for each part, so a line break that the table draws shows as a sign.
        text += &format!("  {name:width$}  {}\n", words.replace('\n', " ⏎ "));
    }
    if !wordless.is_empty() {
        text += &format!("  (no words: {})\n", wordless.join(", "));
    }
    text
}
