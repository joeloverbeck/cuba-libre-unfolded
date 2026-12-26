//! `cuba-dev added-claims`: lists the sentences a change adds that speak of every case or of
//! none, each with a place to say what settles it (#757 retro). The implement skill's "What the
//! change claims" says when to run it.
//!
//! It reads the working tree against the merge base of BASE and `HEAD`: Markdown, comments in
//! Rust and WGSL and the names of their functions, and whole-line `#` comments in shell, TOML
//! and YAML, and in a file without a suffix that opens with `#`. A FILE, such as a draft pull
//! request body, is read whole, as Markdown. It skips fenced code and block comments. It goes by
//! lines and parses no code, so Rust that a string quotes reads as Rust.
//!
//! A sentence that already stood in one of the changed files is left out, also when it moved
//! between them or its lines wrap elsewhere. So a list holds what the change says anew, and not
//! an old sentence that the change made untrue.

use anyhow::{Context, Result, bail};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Write,
    path::Path,
    process::Command,
};

pub const USAGE_LINE: &str = "cuba-dev added-claims LIST BASE [FILE ...]";

/// The words that make a sentence a claim here. On the first commits of #753, #754, #755 and
/// #757 they pick 176 of the 446 sentences added, and 32 of the 55 reworded or removed before
/// the merge. With "one", "same", "first" and "last" they would pick 56 more, 5 of them such.
const CLAIM_WORDS: [&str; 26] = [
    "all",
    "alone",
    "always",
    "any",
    "anybody",
    "anyone",
    "anything",
    "anywhere",
    "both",
    "each",
    "every",
    "everybody",
    "everyone",
    "everything",
    "everywhere",
    "exactly",
    "neither",
    "never",
    "no",
    "nobody",
    "none",
    "nothing",
    "nowhere",
    "only",
    "whenever",
    "wherever",
];

const HEADING: &str = "# What settles each added claim";
const INTRODUCTION: &str = "`cuba-dev added-claims` lists here";
const SETTLED: &str = "  Settled by:";

#[derive(Clone, Copy)]
enum Prose {
    Markdown,
    /// `//` comments and function names.
    Slashes,
    /// Whole-line `#` comments.
    Hash,
}

/// A sentence and where it starts.
#[derive(Clone, Debug, PartialEq)]
struct Sentence {
    place: String,
    line: usize,
    text: String,
}

fn prose_of(path: &str, text: &str) -> Option<Prose> {
    match Path::new(path).extension().and_then(|e| e.to_str()) {
        Some("md") => Some(Prose::Markdown),
        Some("rs" | "wgsl") => Some(Prose::Slashes),
        Some("sh" | "toml" | "yml" | "yaml") => Some(Prose::Hash),
        None if text.starts_with('#') => Some(Prose::Hash),
        _ => None,
    }
}

/// `words` without the marks that open a list item, table row, quotation or heading.
fn unmarked(mut words: &str) -> &str {
    while let Some((mark, rest)) = words.split_once(' ') {
        let numbered = mark
            .strip_suffix('.')
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        let heading = !mark.is_empty() && mark.bytes().all(|b| b == b'#');
        if !(numbered || heading || matches!(mark, "-" | "*" | "+" | ">" | "|")) {
            break;
        }
        words = rest.trim_start();
    }
    words
}

/// The name in a line of code that declares a function.
fn function_name(code: &str) -> Option<&str> {
    let (_, after) = code.split_once("fn ")?;
    let named = |c: char| c.is_alphanumeric() || c == '_';
    let name = &after[..after.find(|c| !named(c)).unwrap_or(after.len())];
    (!name.is_empty()).then_some(name)
}

/// Where each sentence of `text` ends: after a full stop, question or exclamation mark and the
/// quotes, brackets and emphasis it closes, when a space and then code, a capital or a digit
/// follow, whatever quotes, brackets, emphasis or `#` stand before that one. "e.g." and "i.e."
/// end none.
fn sentence_ends(text: &str) -> Vec<usize> {
    let mut ends = Vec::new();
    for (at, mark) in text.char_indices() {
        if !matches!(mark, '.' | '!' | '?')
            || text[..at].ends_with("e.g")
            || text[..at].ends_with("i.e")
        {
            continue;
        }
        let rest = &text[at + 1..];
        let closed = rest.trim_start_matches(['"', '\'', '”', '’', ')', ']', '*', '_', '`']);
        let next = closed.trim_start();
        let opens = next
            .trim_start_matches(['"', '\'', '“', '‘', '(', '[', '*', '_', '#'])
            .starts_with(|c: char| c == '`' || c.is_uppercase() || c.is_ascii_digit());
        if next.len() < closed.len() && opens {
            ends.push(text.len() - closed.len());
        }
    }
    ends.push(text.len());
    ends
}

/// The sentences of one paragraph or comment, given as its lines and their numbers.
fn sentences(place: &str, passage: &[(usize, &str)]) -> Vec<Sentence> {
    let mut text = String::new();
    let mut lines = Vec::new();
    for (line, words) in passage {
        if !text.is_empty() {
            text.push(' ');
        }
        lines.push((text.len(), *line));
        text.push_str(words);
    }
    let mut from = 0;
    let mut found = Vec::new();
    for end in sentence_ends(&text) {
        let start = end - text[from..end].trim_start().len();
        if start < end {
            let line = lines.iter().rev().find(|(at, _)| *at <= start);
            found.push(Sentence {
                place: place.to_owned(),
                line: line.expect("a passage starts at its first line").1,
                text: text[start..end].to_owned(),
            });
        }
        from = end;
    }
    found
}

fn read(place: &str, prose: Prose, text: &str) -> Vec<Sentence> {
    let mut found = Vec::new();
    let mut passage = Vec::new();
    let mut fenced = false;
    for (number, line) in (1..).zip(text.lines()) {
        let line = line.trim();
        let words = match prose {
            Prose::Markdown => Some(line),
            Prose::Slashes => line
                .strip_prefix("//")
                .map(|c| c.trim_start_matches(['/', '!']).trim()),
            Prose::Hash => line
                .strip_prefix('#')
                .filter(|c| !c.starts_with('!'))
                .map(str::trim),
        };
        let opened = words.map(unmarked);
        let fence = opened.is_some_and(|w| w.starts_with("```") || w.starts_with("~~~"));
        fenced = words.is_some() && fenced != fence;
        let kept = opened.filter(|w| !fence && !fenced && !w.is_empty());
        // A mark, a blank line, a fence and a line of code each end the passage before them.
        if opened != words || kept.is_none() {
            found.extend(sentences(place, &std::mem::take(&mut passage)));
        }
        if let Some(words) = kept {
            passage.push((number, words));
        } else if words.is_none() && matches!(prose, Prose::Slashes) {
            if let Some(name) = function_name(line) {
                found.extend(sentences(place, &[(number, &format!("`{name}`"))]));
            }
            if let Some((_, comment)) = line.split_once(" // ") {
                found.extend(sentences(place, &[(number, comment.trim())]));
            }
        }
    }
    found.extend(sentences(place, &passage));
    found
}

fn is_claim(text: &str) -> bool {
    text.split(|c: char| !c.is_alphanumeric())
        .any(|word| CLAIM_WORDS.contains(&word.to_lowercase().as_str()))
}

fn git(dir: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .context("running git")?;
    if !output.status.success() {
        bail!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The claims that the checkout around `dir` adds to `base`, then those of each of `files`.
fn added(dir: &Path, base: &str, files: &[String]) -> Result<Vec<Sentence>> {
    let root = git(dir, &["rev-parse", "--show-toplevel"])?;
    let root = Path::new(root.trim_end_matches('\n'));
    let changed = git(root, &["diff", "--name-status", "-z", "--no-renames", base])?;
    let changed: Vec<&str> = changed.split_terminator('\0').collect();
    let untracked = git(root, &["ls-files", "--others", "--exclude-standard", "-z"])?;

    let mut before = HashSet::new();
    let mut paths = Vec::new();
    for [status, path] in changed.as_chunks::<2>().0 {
        paths.push(*path);
        if *status != "A" {
            let old = git(root, &["show", &format!("{base}:{path}")])?;
            if let Some(prose) = prose_of(path, &old) {
                before.extend(read(path, prose, &old).into_iter().map(|s| s.text));
            }
        }
    }
    paths.extend(untracked.split_terminator('\0'));

    let mut claims = Vec::new();
    for path in paths {
        let file = root.join(path);
        // A deleted file is gone, and a link's target is read by its own path.
        if !fs::symlink_metadata(&file).is_ok_and(|m| m.is_file()) {
            continue;
        }
        let now = fs::read(&file).with_context(|| format!("reading {path}"))?;
        let now = String::from_utf8_lossy(&now);
        if let Some(prose) = prose_of(path, &now) {
            let sentences = read(path, prose, &now).into_iter();
            claims.extend(sentences.filter(|s| !before.contains(&s.text)));
        }
    }
    for file in files {
        let text = fs::read_to_string(dir.join(file)).with_context(|| format!("reading {file}"))?;
        claims.extend(read(file, Prose::Markdown, &text));
    }
    let mut seen = HashSet::new();
    claims.retain(|s| is_claim(&s.text) && seen.insert((s.place.clone(), s.text.clone())));
    Ok(claims)
}

/// The entries of a list this command wrote, each with what its reader filled in, whose further
/// lines are indented. Another line may be an answer that would be lost, so it is an error. An
/// entry that stands twice, and text added to the introduction's line, are not noticed: the later
/// entry counts, and the text goes.
fn entries(list: &str) -> Result<Vec<(Sentence, String)>> {
    let claim = |line: &str| {
        let (place, text) = line.strip_prefix("- ")?.split_once(" — ")?;
        let (place, line) = place.rsplit_once(':')?;
        Some(Sentence {
            place: place.to_owned(),
            line: line.parse().ok()?,
            text: text.to_owned(),
        })
    };
    let mut entries: Vec<(Sentence, String)> = Vec::new();
    let mut lines = (1..).zip(list.lines());
    while let Some((number, line)) = lines.next() {
        if let Some(claim) = claim(line) {
            let settled = lines
                .next()
                .and_then(|(_, next)| next.strip_prefix(SETTLED));
            let settled = settled
                .with_context(|| format!("line {} should open with {SETTLED:?}", number + 1))?;
            entries.push((claim, settled.to_owned()));
        } else if let Some((_, settled)) = entries.last_mut()
            && (line.is_empty() || line.starts_with(' '))
        {
            settled.push('\n');
            settled.push_str(line);
        } else if !(line.is_empty() || line == HEADING || line.starts_with(INTRODUCTION)) {
            bail!("line {number} is no part of an entry; indent it, or take it out: {line}");
        }
    }
    for (_, settled) in &mut entries {
        *settled = settled.trim().to_owned();
    }
    Ok(entries)
}

fn execute(dir: &Path, args: &[String], out: &mut impl Write) -> Result<u8> {
    let [list, base, files @ ..] = args else {
        bail!("usage: {USAGE_LINE}");
    };
    let path = dir.join(list);
    let old = match fs::read_to_string(&path) {
        Ok(text) if text.starts_with(HEADING) => text,
        Ok(_) => bail!("{list} exists and is no list of this command; name another"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e).with_context(|| format!("reading {list}")),
    };
    let base = git(dir, &["merge-base", base, "HEAD"])?;
    let base = base.trim();
    let claims = added(dir, base, files)?;

    let old = entries(&old).with_context(|| format!("reading {list}"))?;
    let mut settled: HashMap<_, _> = old
        .iter()
        .map(|(claim, settled)| ((&claim.place, &claim.text), settled.as_str()))
        .collect();
    let mut text = format!(
        "{HEADING}\n\n{INTRODUCTION} what the checkout adds to {base}. After each \"Settled \
         by:\", name the search, line of code, test or run that settles the sentence, indenting \
         any further line, or narrow the sentence. Then run the command again: it keeps what is \
         filled in while the sentence stands, and prints it once the sentence is gone.\n"
    );
    let mut open = 0;
    for claim in &claims {
        let by = settled
            .remove(&(&claim.place, &claim.text))
            .unwrap_or_default();
        open += usize::from(by.is_empty());
        let by = [SETTLED, by].join(if by.is_empty() { "" } else { " " });
        text += &format!(
            "\n- {}:{} — {}\n{by}\n",
            claim.place, claim.line, claim.text
        );
    }
    fs::write(&path, text).with_context(|| format!("writing {list}"))?;

    for (claim, by) in &old {
        if !by.is_empty() && settled.contains_key(&(&claim.place, &claim.text)) {
            writeln!(
                out,
                "gone: {} — {}\n{SETTLED} {by}",
                claim.place, claim.text
            )?;
        }
    }
    writeln!(out, "{list}: {} claims, {open} not settled", claims.len())?;
    Ok(u8::from(open > 0))
}

pub fn run(args: &[String]) -> u8 {
    execute(Path::new("."), args, &mut std::io::stdout()).unwrap_or_else(|err| {
        eprintln!("cuba-dev added-claims: {err:#}");
        2
    })
}

#[cfg(test)]
#[path = "added_claims/tests.rs"]
mod tests;
