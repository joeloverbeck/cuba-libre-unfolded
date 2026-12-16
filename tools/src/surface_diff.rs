//! `cuba-dev surface-diff BASE CAND [--list FILE]`: compares two JSONL dumps of the same kind
//! taken at two revisions, a change detector for promises of unchanged behaviour (#517, #513). It
//! never says which side is right.
//!
//! Each dump line is a JSON object with a string `key`, an optional string `label` that names
//! the record for a reader, and either `record`, any JSON value, or `same_as`, the key of an
//! earlier line whose record this line shares (so a dump of many identical records stays small).
//! Keys are unique within a dump. The comparison knows nothing of a record's fields.
//!
//! Records are paired by key. Within a pair, objects are compared by member and arrays of equal
//! length by element; anything else that differs is one change at its JSON path. Changes are
//! grouped by path, with array indices as `[*]`, and counted in records. Standard output stays
//! bounded whatever the dumps' size: per-field totals, the most frequent paths with up to three
//! examples each, and the keys found on one side only, in a bounded number of lines, with each
//! key, label, field, path and value cut to a bounded length. The complete list of distinct
//! changes is written to FILE, by default CAND with `.diff.txt` appended; a FILE that resolves
//! to either dump is refused. Exits 0 when nothing differs, 1 when something does, and 2 on any
//! error.

use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fmt::Write as _,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

/// Examples printed for each path.
pub const EXAMPLES: usize = 3;
/// Paths and fields printed on standard output; the rest are only in the list.
pub const PRINTED: usize = 40;
/// Keys printed for each side's unpaired keys.
const UNPAIRED_PRINTED: usize = 3;
/// Characters of each key, label, field, path and value printed on standard output.
pub const PRINTED_CHARS: usize = 160;
/// Characters of each value in the list, which keeps keys, labels and paths whole.
pub const LISTED_CHARS: usize = 2000;

/// One dump: its keys in file order and their records, each distinct record held once.
pub struct Dump {
    entries: Vec<Entry>,
    index: HashMap<String, usize>,
    /// Each distinct record's text, once: two entries share an id exactly when their records
    /// are equal.
    records: Vec<Arc<str>>,
}

struct Entry {
    key: String,
    label: String,
    /// The record's id, its index in `Dump::records`.
    record: usize,
}

impl Dump {
    pub fn read(input: impl BufRead) -> Result<Self> {
        let mut entries: Vec<Entry> = vec![];
        let mut index: HashMap<String, usize> = HashMap::new();
        let mut records: Vec<Arc<str>> = vec![];
        let mut ids: HashMap<Arc<str>, usize> = HashMap::new();
        for (n, line) in input.lines().enumerate() {
            let line = line.with_context(|| format!("line {}", n + 1))?;
            if line.trim().is_empty() {
                continue;
            }
            let entry = (|| -> Result<Entry> {
                let Value::Object(mut fields) = serde_json::from_str(&line)? else {
                    bail!("not a JSON object");
                };
                let Some(Value::String(key)) = fields.remove("key") else {
                    bail!("no string \"key\"");
                };
                let label = match fields.remove("label") {
                    None => key.clone(),
                    Some(Value::String(label)) => label,
                    Some(_) => bail!("\"label\" is not a string"),
                };
                let record = match (fields.remove("record"), fields.remove("same_as")) {
                    (Some(record), None) => {
                        let text: Arc<str> = record.to_string().into();
                        *ids.entry(Arc::clone(&text)).or_insert_with(|| {
                            records.push(text);
                            records.len() - 1
                        })
                    }
                    (None, Some(Value::String(earlier))) => match index.get(&earlier) {
                        Some(&i) => entries[i].record,
                        None => bail!("\"same_as\" names {earlier:?}, which no earlier line has"),
                    },
                    (None, Some(_)) => bail!("\"same_as\" is not a string"),
                    _ => bail!("needs exactly one of \"record\" and \"same_as\""),
                };
                if let Some(other) = fields.keys().next() {
                    bail!("unknown member {other:?}");
                }
                if index.contains_key(&key) {
                    bail!("key {key:?} repeats an earlier line's");
                }
                Ok(Entry { key, label, record })
            })()
            .with_context(|| format!("line {}", n + 1))?;
            index.insert(entry.key.clone(), entries.len());
            entries.push(entry);
        }
        Ok(Self {
            entries,
            index,
            records,
        })
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Segment {
    Key(String),
    Index(usize),
}

fn plain(key: &str) -> bool {
    let mut chars = key.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The path as written: `a.b[2]["c:d"]`, with each index as `[*]` when `pattern`.
fn render(path: &[Segment], pattern: bool) -> String {
    let mut out = String::new();
    for segment in path {
        match segment {
            Segment::Key(key) if plain(key) => {
                if !out.is_empty() {
                    out.push('.');
                }
                out.push_str(key);
            }
            Segment::Key(key) => {
                let _ = write!(out, "[{}]", Value::from(key.as_str()));
            }
            Segment::Index(_) if pattern => out.push_str("[*]"),
            Segment::Index(i) => {
                let _ = write!(out, "[{i}]");
            }
        }
    }
    if out.is_empty() {
        out.push_str("(record)");
    }
    out
}

/// A coarser group than the path: its first and its last member names.
fn field(path: &[Segment]) -> String {
    let names: Vec<&Segment> = path
        .iter()
        .filter(|s| matches!(s, Segment::Key(_)))
        .collect();
    match (names.first(), names.last()) {
        (Some(first), Some(last)) if names.len() > 1 => format!(
            "{} … {}",
            render(std::slice::from_ref(*first), true),
            render(std::slice::from_ref(*last), true).trim_start_matches('.')
        ),
        (Some(first), _) => render(std::slice::from_ref(*first), true),
        _ => "(record)".into(),
    }
}

struct Change {
    path: Vec<Segment>,
    old: Option<Value>,
    new: Option<Value>,
}

fn diff(path: &mut Vec<Segment>, old: Option<&Value>, new: Option<&Value>, out: &mut Vec<Change>) {
    match (old, new) {
        (Some(Value::Object(a)), Some(Value::Object(b))) => {
            let names: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
            for name in names {
                path.push(Segment::Key(name.clone()));
                diff(path, a.get(name), b.get(name), out);
                path.pop();
            }
        }
        (Some(Value::Array(a)), Some(Value::Array(b))) if a.len() == b.len() => {
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                path.push(Segment::Index(i));
                diff(path, Some(x), Some(y), out);
                path.pop();
            }
        }
        _ if old == new => {}
        _ => out.push(Change {
            path: path.clone(),
            old: old.cloned(),
            new: new.cloned(),
        }),
    }
}

/// The first change between two values in this module's path order, as its written path
/// (`(record)` for the values themselves) and the two values there; `None` when they match.
pub fn first_change(old: &Value, new: &Value) -> Option<(String, Option<Value>, Option<Value>)> {
    let mut changes = vec![];
    diff(&mut vec![], Some(old), Some(new), &mut changes);
    changes
        .into_iter()
        .next()
        .map(|c| (render(&c.path, false), c.old, c.new))
}

/// `text` cut to `limit` characters, marked with `…` when cut.
pub fn cut(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        text.to_string()
    } else {
        let kept: String = text.chars().take(limit).collect();
        format!("{kept}…")
    }
}

/// A changed value as JSON, cut to `limit` characters.
pub fn cut_value(value: &Option<Value>, limit: usize) -> String {
    let text = value
        .as_ref()
        .map_or_else(|| "(absent)".to_string(), Value::to_string);
    cut(&text, limit)
}

struct Example {
    label: String,
    path: String,
    old: Option<Value>,
    new: Option<Value>,
}

#[derive(Default)]
struct Group {
    records: usize,
    examples: Vec<Example>,
    /// Each distinct change: (path, old, new) → (records, first record's label).
    distinct: BTreeMap<(String, String, String), (usize, String)>,
}

/// What differs between two dumps.
pub struct Comparison {
    base_keys: usize,
    candidate_keys: usize,
    paired: usize,
    differing: usize,
    base_only: Vec<(String, String)>,
    candidate_only: Vec<(String, String)>,
    fields: BTreeMap<String, usize>,
    paths: BTreeMap<String, Group>,
}

impl Comparison {
    pub fn new(base: &Dump, candidate: &Dump) -> Self {
        // Each distinct pair of differing records is compared once, for all keys sharing it.
        // A pair of record ids names a pair of distinct records (`Dump::records`).
        let mut pairs: Vec<(usize, usize, Vec<usize>)> = vec![];
        let mut pair_index: HashMap<(usize, usize), usize> = HashMap::new();
        let mut paired = 0;
        let mut base_only = vec![];
        for (i, entry) in base.entries.iter().enumerate() {
            let Some(&j) = candidate.index.get(&entry.key) else {
                base_only.push((entry.key.clone(), entry.label.clone()));
                continue;
            };
            paired += 1;
            let (old, new) = (entry.record, candidate.entries[j].record);
            if base.records[old] == candidate.records[new] {
                continue;
            }
            let n = *pair_index.entry((old, new)).or_insert_with(|| {
                pairs.push((old, new, vec![]));
                pairs.len() - 1
            });
            pairs[n].2.push(i);
        }
        let candidate_only = candidate
            .entries
            .iter()
            .filter(|e| !base.index.contains_key(&e.key))
            .map(|e| (e.key.clone(), e.label.clone()))
            .collect();

        let mut comparison = Self {
            base_keys: base.len(),
            candidate_keys: candidate.len(),
            paired,
            differing: 0,
            base_only,
            candidate_only,
            fields: BTreeMap::new(),
            paths: BTreeMap::new(),
        };
        for (old, new, keys) in pairs {
            let old: Value = serde_json::from_str(&base.records[old]).expect("read as JSON");
            let new: Value = serde_json::from_str(&candidate.records[new]).expect("read as JSON");
            let mut changes = vec![];
            diff(&mut vec![], Some(&old), Some(&new), &mut changes);
            if changes.is_empty() {
                continue;
            }
            let records = keys.len();
            let label = &base.entries[keys[0]].label;
            comparison.differing += records;
            let mut fields = BTreeSet::new();
            let mut patterns = BTreeSet::new();
            for change in changes {
                fields.insert(field(&change.path));
                let pattern = render(&change.path, true);
                let path = render(&change.path, false);
                let group = comparison.paths.entry(pattern.clone()).or_default();
                if patterns.insert(pattern) {
                    group.records += records;
                }
                let listed = (
                    path.clone(),
                    cut_value(&change.old, LISTED_CHARS),
                    cut_value(&change.new, LISTED_CHARS),
                );
                group.distinct.entry(listed).or_insert((0, label.clone())).0 += records;
                // Examples show different changes: the same change in other records adds
                // nothing a reader needs.
                let already_an_example = group
                    .examples
                    .iter()
                    .any(|e| e.old == change.old && e.new == change.new);
                if group.examples.len() < EXAMPLES && !already_an_example {
                    group.examples.push(Example {
                        label: label.clone(),
                        path,
                        old: change.old,
                        new: change.new,
                    });
                }
            }
            for field in fields {
                *comparison.fields.entry(field).or_default() += records;
            }
        }
        comparison
    }

    /// 0 when nothing differs, 1 otherwise.
    pub fn status(&self) -> u8 {
        u8::from(
            self.differing > 0 || !self.base_only.is_empty() || !self.candidate_only.is_empty(),
        )
    }

    fn by_count<T>(map: &BTreeMap<String, T>, count: impl Fn(&T) -> usize) -> Vec<(&String, &T)> {
        let mut sorted: Vec<_> = map.iter().collect();
        sorted.sort_by(|a, b| count(b.1).cmp(&count(a.1)).then(a.0.cmp(b.0)));
        sorted
    }

    /// The bounded summary for standard output.
    pub fn summary(&self, list: &Path) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "surface-diff: {} base keys, {} candidate keys; {} paired, {} differ; {} only in base, {} only in candidate",
            self.base_keys,
            self.candidate_keys,
            self.paired,
            self.differing,
            self.base_only.len(),
            self.candidate_only.len()
        );
        for (side, keys) in [
            ("base", &self.base_only),
            ("candidate", &self.candidate_only),
        ] {
            if keys.is_empty() {
                continue;
            }
            let _ = writeln!(out, "only in {side}: {}", keys.len());
            for (key, label) in keys.iter().take(UNPAIRED_PRINTED) {
                let _ = writeln!(
                    out,
                    "  {} [{}]",
                    cut(label, PRINTED_CHARS),
                    cut(key, PRINTED_CHARS)
                );
            }
        }
        if !self.fields.is_empty() {
            let _ = writeln!(out, "fields (records that differ):");
            for (field, records) in Self::by_count(&self.fields, |n| *n)
                .into_iter()
                .take(PRINTED)
            {
                let _ = writeln!(out, "{records:>8}  {}", cut(field, PRINTED_CHARS));
            }
            if self.fields.len() > PRINTED {
                let _ = writeln!(
                    out,
                    "  … {} more fields in the list",
                    self.fields.len() - PRINTED
                );
            }
            let _ = writeln!(
                out,
                "paths (records that differ, up to {EXAMPLES} different examples):"
            );
            let paths = Self::by_count(&self.paths, |g| g.records);
            for (pattern, group) in paths.iter().take(PRINTED) {
                let _ = writeln!(out, "{:>8}  {}", group.records, cut(pattern, PRINTED_CHARS));
                for example in &group.examples {
                    let _ = writeln!(
                        out,
                        "          {} · {}: {} → {}",
                        cut(&example.label, PRINTED_CHARS),
                        cut(&example.path, PRINTED_CHARS),
                        cut_value(&example.old, PRINTED_CHARS),
                        cut_value(&example.new, PRINTED_CHARS)
                    );
                }
            }
            if paths.len() > PRINTED {
                let _ = writeln!(out, "  … {} more paths in the list", paths.len() - PRINTED);
            }
        }
        let _ = writeln!(out, "complete list: {}", list.display());
        out
    }

    /// Every unpaired key and every distinct change, with the records it occurs in.
    pub fn write_list(&self, mut out: impl Write, base: &Path, candidate: &Path) -> Result<()> {
        writeln!(out, "surface-diff complete list")?;
        writeln!(out, "base: {} ({} keys)", base.display(), self.base_keys)?;
        writeln!(
            out,
            "candidate: {} ({} keys)",
            candidate.display(),
            self.candidate_keys
        )?;
        writeln!(
            out,
            "paired: {}, differing: {}",
            self.paired, self.differing
        )?;
        for (side, keys) in [
            ("base", &self.base_only),
            ("candidate", &self.candidate_only),
        ] {
            writeln!(out, "\n== only in {side} ({})", keys.len())?;
            for (key, label) in keys {
                writeln!(out, "{key}\t{label}")?;
            }
        }
        writeln!(out, "\n== fields ({})", self.fields.len())?;
        for (field, records) in Self::by_count(&self.fields, |n| *n) {
            writeln!(out, "{records:>8}  {field}")?;
        }
        writeln!(out, "\n== paths ({})", self.paths.len())?;
        for (pattern, group) in Self::by_count(&self.paths, |g| g.records) {
            writeln!(out, "\n## {pattern} ({} records)", group.records)?;
            for ((path, old, new), (records, label)) in &group.distinct {
                writeln!(out, "{records:>8}  {path}: {old} → {new}  [first: {label}]")?;
            }
        }
        Ok(())
    }
}

fn read(path: &Path) -> Result<Dump> {
    let file = std::fs::File::open(path).with_context(|| format!("{}", path.display()))?;
    Dump::read(BufReader::new(file)).with_context(|| format!("{}", path.display()))
}

/// The file `path` names, whatever its spelling: canonical when it exists, else its canonical
/// directory and its name, so `./cand.jsonl`, `sub/../cand.jsonl` and a link to it are one file.
pub fn resolved(path: &Path) -> PathBuf {
    if let Ok(path) = path.canonicalize() {
        return path;
    }
    let parent = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    match (parent.canonicalize(), path.file_name()) {
        (Ok(parent), Some(name)) => parent.join(name),
        _ => path.to_path_buf(),
    }
}

pub const USAGE_LINE: &str = "cuba-dev surface-diff BASE CAND [--list FILE]";

fn compare(args: &[String]) -> Result<u8> {
    let (base, candidate, list) = match args {
        [base, candidate] => (base, candidate, None),
        [base, candidate, flag, list] if flag == "--list" => (base, candidate, Some(list)),
        _ => bail!("usage: {USAGE_LINE}"),
    };
    let (base, candidate) = (PathBuf::from(base), PathBuf::from(candidate));
    let list = list.map_or_else(
        || {
            let mut path = candidate.clone().into_os_string();
            path.push(".diff.txt");
            PathBuf::from(path)
        },
        PathBuf::from,
    );
    let target = resolved(&list);
    if target == resolved(&base) || target == resolved(&candidate) {
        bail!("the list {} would replace a dump", list.display());
    }
    let comparison = Comparison::new(&read(&base)?, &read(&candidate)?);
    let file = std::fs::File::create(&list).with_context(|| format!("{}", list.display()))?;
    let mut writer = std::io::BufWriter::new(file);
    comparison.write_list(&mut writer, &base, &candidate)?;
    writer.flush()?;
    print!("{}", comparison.summary(&list));
    Ok(comparison.status())
}

/// The command: its exit status, 2 for any error.
pub fn run(args: &[String]) -> u8 {
    compare(args).unwrap_or_else(|e| {
        eprintln!("cuba-dev surface-diff: {e:#}");
        2
    })
}

#[cfg(test)]
#[path = "surface_diff/tests.rs"]
mod tests;
