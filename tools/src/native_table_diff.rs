//! `cuba-dev native-table-diff RUN_A RUN_B --field NAME [--all-replies] [--list FILE]`:
//! compares two native runs' recorded seat tables per test (#571). Captures cannot show that a
//! change leaves the suite's output unchanged, since two captures of one position can differ;
//! this shows only that the recorded table values match, never the pixels.
//!
//! A run is a native evidence directory, or a `scripts/native-shards` directory whose
//! subdirectories are all `shard-N`; the shard a test ran in is ignored. Each test directory is a
//! `tempfile` directory, its prefix and a random `-XXXXXX`, so a test's key is its name without
//! that suffix, and a subdirectory holding replies adds its path (`donated-terror/late-oriente-first`).
//! A test directory with no replies below it, such as a capture-only test, has no key and is
//! counted. A run with no replies at all is an error.
//!
//! A directory's replies, `NNN[-…]-response.jsonl`, are read in request order. Every reply must
//! be JSON with a `settled` flag, a `table` and the named field, whether it counts or not. By
//! default only settled replies count. Their `table.NAME` values, with consecutive repeats
//! collapsed and `null` kept, form the directory's sequence; request numbers, which shift when a
//! step settles in more requests, never enter it. A call without `--field` is refused before
//! either run is read, since whole tables take too much memory (#578). When several
//! directories share a key, as when a test loops or two tests share a prefix, their sequences
//! compare in any order, each repeated sequence counted once per directory.
//!
//! Each run becomes a `surface-diff` dump in memory, one line per key, compared by
//! `surface_diff::Comparison`. The summary adds the ambiguous keys found in either run and, for up
//! to 40 differing keys, the first difference, at surface-diff's first changed path inside the
//! value. FILE, by default `RUN_B.table-diff.txt` beside RUN_B, holds the complete lists; a FILE
//! that is a link, or that resolves inside either run, is refused. Exits 0 when nothing differs,
//! 1 when something does, and 2 on any error.

use crate::surface_diff::{
    Comparison, Dump, LISTED_CHARS, PRINTED_CHARS, cut, cut_value, first_change, resolved,
};
use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fmt::Write as _,
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
};

pub struct Options {
    /// The compared `table` field: the command never compares whole tables (#578).
    pub field: String,
    pub all_replies: bool,
}

/// One run's recorded values: each test key's directories, each as its sequence of values with
/// consecutive repeats collapsed, the sequences sorted by their JSON text.
pub struct Run {
    keys: BTreeMap<String, Vec<Vec<Value>>>,
    /// Directories that hold replies.
    directories: usize,
    replies: usize,
    /// Replies skipped as unsettled.
    unsettled: usize,
    /// Test directories with no reply anywhere below them, such as capture-only tests.
    without_replies: usize,
}

/// A test directory's name without the random suffix `tempfile` appends to its prefix.
fn test_name(name: &str) -> &str {
    let bytes = name.as_bytes();
    match bytes.len().checked_sub(7) {
        Some(cut)
            if bytes[cut] == b'-' && bytes[cut + 1..].iter().all(u8::is_ascii_alphanumeric) =>
        {
            &name[..cut]
        }
        _ => name,
    }
}

/// The request number a reply's file name starts with, for files named `NNN-…-response.jsonl`.
fn request(name: &str) -> Option<u64> {
    let stem = name.strip_suffix("-response.jsonl")?;
    let digits = stem.split('-').next()?;
    digits.parse().ok()
}

fn subdirectories(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut dirs = vec![];
    for entry in fs::read_dir(dir).with_context(|| format!("{}", dir.display()))? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            dirs.push(entry.path());
        }
    }
    dirs.sort();
    Ok(dirs)
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A `scripts/native-shards` shard directory: `shard-` and a number.
fn is_shard(name: &str) -> bool {
    name.strip_prefix("shard-")
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

impl Run {
    pub fn read(root: &Path, options: &Options) -> Result<Self> {
        let mut run = Self {
            keys: BTreeMap::new(),
            directories: 0,
            replies: 0,
            unsettled: 0,
            without_replies: 0,
        };
        let top = subdirectories(root)?;
        let sharded = !top.is_empty() && top.iter().all(|d| is_shard(&file_name(d)));
        let tests = if sharded {
            let mut tests = vec![];
            for shard in &top {
                tests.extend(subdirectories(shard)?);
            }
            tests
        } else {
            top
        };
        for test in tests {
            let key = test_name(&file_name(&test)).to_string();
            let before = run.directories;
            run.read_tree(&test, &key, options)?;
            if run.directories == before {
                run.without_replies += 1;
            }
        }
        if run.keys.is_empty() {
            bail!("{}: no seat replies in this run", root.display());
        }
        for sequences in run.keys.values_mut() {
            // Directories sharing a key compare in any order, since the order they were made in
            // can change between runs; a repeated sequence still counts once for each directory.
            sequences.sort_by_cached_key(|s| Value::from(s.clone()).to_string());
        }
        Ok(run)
    }

    /// Reads `dir` and each directory below it that holds replies, under `key` and its path.
    fn read_tree(&mut self, dir: &Path, key: &str, options: &Options) -> Result<()> {
        let mut replies = vec![];
        for entry in fs::read_dir(dir).with_context(|| format!("{}", dir.display()))? {
            let path = entry?.path();
            if let Some(n) = request(&file_name(&path)) {
                replies.push((n, path));
            }
        }
        replies.sort();
        if !replies.is_empty() {
            self.directories += 1;
            let mut sequence: Vec<Value> = vec![];
            for (_, path) in &replies {
                self.replies += 1;
                match read_reply(path, options)? {
                    None => self.unsettled += 1,
                    Some(value) if sequence.last() != Some(&value) => sequence.push(value),
                    Some(_) => {}
                }
            }
            self.keys.entry(key.to_string()).or_default().push(sequence);
        }
        for sub in subdirectories(dir)? {
            self.read_tree(&sub, &format!("{key}/{}", file_name(&sub)), options)?;
        }
        Ok(())
    }
}

/// The reply's compared value, or `None` for an unsettled reply the options skip.
fn read_reply(path: &Path, options: &Options) -> Result<Option<Value>> {
    let text = fs::read_to_string(path).with_context(|| format!("{}", path.display()))?;
    let reply: Value =
        serde_json::from_str(&text).with_context(|| format!("{}", path.display()))?;
    // Every reply is checked, skipped or not, so a malformed one is never hidden.
    let Some(&Value::Bool(settled)) = reply.get("settled") else {
        bail!("{}: no settled flag", path.display());
    };
    let Some(table @ Value::Object(_)) = reply.get("table") else {
        bail!("{}: no table", path.display());
    };
    let field = &options.field;
    let Some(value) = table.get(field) else {
        bail!("{}: no table.{field}", path.display());
    };
    Ok((settled || options.all_replies).then(|| value.clone()))
}

/// Keys printed for each list on standard output; the rest are only in the complete list.
const PRINTED_KEYS: usize = 40;

/// Where two differing values first differ, as a written path (empty for the values themselves)
/// and the two values there: surface-diff's first change, followed into arrays of unequal length,
/// which it reports whole, to their first differing element.
fn locate(x: &Value, y: &Value) -> (String, Option<Value>, Option<Value>) {
    let (path, old, new) = match first_change(x, y) {
        Some((path, old, new)) if path != "(record)" => (path, old, new),
        _ => (String::new(), Some(x.clone()), Some(y.clone())),
    };
    if let (Some(Value::Array(p)), Some(Value::Array(q))) = (&old, &new)
        && let Some(n) = (0..p.len().max(q.len())).find(|&n| p.get(n) != q.get(n))
    {
        let here = format!("{path}[{n}]");
        return match (p.get(n), q.get(n)) {
            (Some(e), Some(f)) => {
                let (inner, old, new) = locate(e, f);
                let path = match inner.chars().next() {
                    None => here,
                    Some('[') => format!("{here}{inner}"),
                    Some(_) => format!("{here}.{inner}"),
                };
                (path, old, new)
            }
            (e, f) => (here, e.cloned(), f.cloned()),
        };
    }
    (path, old, new)
}

/// Where two keys' records first differ: the directory (when either side has several) and the
/// value, both counted from 1, with the two values there.
fn first_difference(a: &[Vec<Value>], b: &[Vec<Value>], limit: usize) -> Option<String> {
    let j = (0..a.len().max(b.len())).find(|&j| a.get(j) != b.get(j))?;
    let (sa, sb) = (
        a.get(j).map_or(&[][..], Vec::as_slice),
        b.get(j).map_or(&[][..], Vec::as_slice),
    );
    let i = (0..sa.len().max(sb.len())).find(|&i| sa.get(i) != sb.get(i));
    let directory = if a.len() > 1 || b.len() > 1 {
        format!("directory {} of {} and {}, ", j + 1, a.len(), b.len())
    } else {
        String::new()
    };
    Some(match i {
        Some(i) => {
            // Where both have a value, show where inside it they differ, so that a long value
            // shows its change rather than its common start.
            let (at, old, new) = match (sa.get(i), sb.get(i)) {
                (Some(x), Some(y)) => match locate(x, y) {
                    (path, old, new) if !path.is_empty() => (format!(" at {path}"), old, new),
                    (_, old, new) => (String::new(), old, new),
                },
                (x, y) => (String::new(), x.cloned(), y.cloned()),
            };
            format!(
                "{directory}value {}{at}: {} → {}",
                i + 1,
                cut_value(&old, limit),
                cut_value(&new, limit)
            )
        }
        // One side has a directory the other lacks, and it holds no settled value.
        None => format!("{directory}no settled value on one side"),
    })
}

impl Run {
    /// The run as a `surface-diff` dump: one line per key, its record the key's sequences.
    fn dump(&self) -> Result<Dump> {
        let mut text = String::new();
        for (key, sequences) in &self.keys {
            text.push_str(&serde_json::json!({"key": key, "record": sequences}).to_string());
            text.push('\n');
        }
        Dump::read(Cursor::new(text))
    }

    fn describe(&self, side: &str, path: &Path) -> String {
        format!(
            "{side}: {}: {} keys in {} directories; {} replies, {} unsettled skipped; {} test directories without seat replies",
            path.display(),
            self.keys.len(),
            self.directories,
            self.replies,
            self.unsettled,
            self.without_replies
        )
    }
}

fn parse(args: &[String]) -> Result<(PathBuf, PathBuf, Options, Option<PathBuf>)> {
    let usage =
        "usage: cuba-dev native-table-diff RUN_A RUN_B --field NAME [--all-replies] [--list FILE]";
    let [a, b, rest @ ..] = args else {
        bail!("{usage}");
    };
    let (mut field, mut all_replies, mut list) = (None, false, None);
    let mut rest = rest.iter();
    while let Some(flag) = rest.next() {
        match flag.as_str() {
            "--field" => field = Some(rest.next().context(usage)?.clone()),
            "--list" => list = Some(PathBuf::from(rest.next().context(usage)?)),
            "--all-replies" => all_replies = true,
            _ => bail!("{usage}"),
        }
    }
    // A field is required (#578), refused before the list or either run is read.
    let Some(field) = field else {
        bail!("a field is required: pass --field NAME\n{usage}");
    };
    let options = Options { field, all_replies };
    Ok((PathBuf::from(a), PathBuf::from(b), options, list))
}

/// The command, writing its summary to `out`: 0 when nothing differs, 1 otherwise.
pub fn compare(args: &[String], out: &mut impl Write) -> Result<u8> {
    let (a, b, options, list) = parse(args)?;
    let list = match list {
        Some(list) => list,
        // Beside RUN_B, whatever its spelling (`run/`, `.`).
        None => {
            let run = resolved(&b);
            let name = run.file_name().context("RUN_B names no directory")?;
            run.with_file_name(format!("{}.table-diff.txt", name.to_string_lossy()))
        }
    };
    // A link could lead anywhere, through any chain: the list must be named as itself. Its
    // directory may still be reached through links, which resolving the path follows.
    if fs::symlink_metadata(&list).is_ok_and(|m| m.file_type().is_symlink()) {
        bail!(
            "the list {} is a link; name the file itself",
            list.display()
        );
    }
    let target = resolved(&list);
    for run in [&a, &b] {
        if target.starts_with(resolved(run)) {
            bail!("the list {} is inside a run", list.display());
        }
    }
    let (base, candidate) = (Run::read(&a, &options)?, Run::read(&b, &options)?);
    let comparison = Comparison::new(&base.dump()?, &candidate.dump()?);

    let mut ambiguous = vec![];
    let mut differing = vec![];
    let mut paired = 0;
    let keys: std::collections::BTreeSet<&String> =
        base.keys.keys().chain(candidate.keys.keys()).collect();
    for key in keys {
        let (sa, sb) = (base.keys.get(key), candidate.keys.get(key));
        let count = |s: Option<&Vec<Vec<Value>>>| s.map_or(0, Vec::len);
        if count(sa) > 1 || count(sb) > 1 {
            ambiguous.push(format!(
                "{key} ({} and {} directories)",
                count(sa),
                count(sb)
            ));
        }
        let (Some(sa), Some(sb)) = (sa, sb) else {
            continue;
        };
        paired += 1;
        if let Some(at) = first_difference(sa, sb, LISTED_CHARS) {
            differing.push((key, at));
        }
    }

    let mut text = String::new();
    let _ = writeln!(
        text,
        "native-table-diff: table.{}, {}",
        options.field,
        if options.all_replies {
            "all replies"
        } else {
            "settled replies only"
        }
    );
    let _ = writeln!(text, "{}", base.describe("base", &a));
    let _ = writeln!(text, "{}", candidate.describe("candidate", &b));
    let _ = writeln!(
        text,
        "ambiguous keys (directories compared in any order): {}",
        ambiguous.len()
    );
    for line in ambiguous.iter().take(PRINTED_KEYS) {
        let _ = writeln!(text, "  {}", cut(line, PRINTED_CHARS));
    }
    let _ = writeln!(
        text,
        "{paired} keys compared, {} differ (first difference of each, up to {PRINTED_KEYS}):",
        differing.len()
    );
    for (key, at) in differing.iter().take(PRINTED_KEYS) {
        let _ = writeln!(
            text,
            "  {}: {}",
            cut(key, PRINTED_CHARS),
            cut(at, PRINTED_CHARS * 2)
        );
    }
    for (count, what) in [
        (ambiguous.len(), "ambiguous"),
        (differing.len(), "differing"),
    ] {
        if count > PRINTED_KEYS {
            let _ = writeln!(
                text,
                "  … {} more {what} keys in the list",
                count - PRINTED_KEYS
            );
        }
    }

    let file = fs::File::create(&list).with_context(|| format!("{}", list.display()))?;
    let mut writer = std::io::BufWriter::new(file);
    writeln!(writer, "native-table-diff complete list")?;
    writeln!(writer, "{}", base.describe("base", &a))?;
    writeln!(writer, "{}", candidate.describe("candidate", &b))?;
    writeln!(writer, "\n== ambiguous keys ({})", ambiguous.len())?;
    for line in &ambiguous {
        writeln!(writer, "{line}")?;
    }
    writeln!(
        writer,
        "\n== differing keys ({}), first difference of each",
        differing.len()
    )?;
    for (key, at) in &differing {
        writeln!(writer, "{key}: {at}")?;
    }
    writeln!(writer, "\n== surface-diff of the keys' records")?;
    comparison.write_list(&mut writer, &a, &b)?;
    writer.flush()?;

    text.push_str(&comparison.summary(&list));
    out.write_all(text.as_bytes())?;
    Ok(comparison.status())
}

/// The command: its exit status, 2 for any error.
pub fn run(args: &[String]) -> u8 {
    compare(args, &mut std::io::stdout()).unwrap_or_else(|e| {
        eprintln!("cuba-dev native-table-diff: {e:#}");
        2
    })
}

#[cfg(test)]
#[path = "native_table_diff/tests.rs"]
mod tests;
