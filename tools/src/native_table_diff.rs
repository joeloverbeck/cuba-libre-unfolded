//! `cuba-dev native-table-diff RUN_A RUN_B --field NAME [--all-replies] [--list FILE]`:
//! compares two native runs' recorded seat tables per test (#571). Captures cannot show that a
//! change leaves the suite's output unchanged, since two captures of one position can differ;
//! this shows only that the recorded table values match, never the pixels.
//!
//! A run is a native evidence directory, or a `scripts/native-shards` directory whose
//! subdirectories are all `shard-N`; the shard a test ran in is ignored. Each test directory is a
//! `tempfile` directory, its prefix and a random `-XXXXXX`, so a test's key is its name without
//! that suffix, and a subdirectory holding replies adds its path (`donated-terror/late-oriente-first`).
//! A compacted shard (or single run) may store its test directories in `evidence.tar.zst`, which
//! is streamed directly without unpacking to disk. A test directory with no replies below it, such
//! as a capture-only test, has no key and is counted. A run with no replies at all is an error.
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
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs,
    io::{self, BufReader, Cursor, Read, Write},
    path::{Path, PathBuf},
    process::{Command, ExitStatus, Stdio},
};

#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;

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

struct ArchivedReply {
    request: u64,
    filename: String,
    value: Option<Value>,
}

fn is_sigpipe(status: ExitStatus) -> bool {
    #[cfg(unix)]
    {
        status.signal() == Some(13)
    }
    #[cfg(not(unix))]
    {
        let _ = status;
        false
    }
}

fn zstd_error(archive: &Path, status: ExitStatus, stderr: &[u8]) -> anyhow::Error {
    let stderr_text = String::from_utf8_lossy(stderr);
    anyhow::anyhow!(
        "{}: zstd failed ({}): {}",
        archive.display(),
        status,
        stderr_text.trim()
    )
}

const ARCHIVE_NAME: &str = "evidence.tar.zst";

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
        if sharded {
            for shard in &top {
                run.read_container(shard, options)?;
            }
        } else {
            run.read_container(root, options)?;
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

    /// Reads unpacked test directories and, if present, `evidence.tar.zst` in one run or shard.
    fn read_container(&mut self, dir: &Path, options: &Options) -> Result<()> {
        for test in subdirectories(dir)? {
            let key = test_name(&file_name(&test)).to_string();
            let before = self.directories;
            self.read_tree(&test, &key, options)?;
            if self.directories == before {
                self.without_replies += 1;
            }
        }
        let archive = dir.join(ARCHIVE_NAME);
        match fs::symlink_metadata(&archive) {
            Ok(meta) => {
                if meta.file_type().is_symlink() {
                    bail!("{}: archive is a link; refuse to follow", archive.display());
                }
                self.read_archive(&archive, options)?;
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(err).with_context(|| format!("{}", archive.display())),
        }
        Ok(())
    }

    /// Streams a `tar.zst` shard archive through `zstd -dc` without extracting to disk.
    fn read_archive(&mut self, archive: &Path, options: &Options) -> Result<()> {
        let mut child = Command::new("zstd")
            .args(["-dc", "--"])
            .arg(archive)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| format!("starting zstd to read {}", archive.display()))?;
        let stdout = child.stdout.take().expect("piped stdout");
        let mut stderr = child.stderr.take().expect("piped stderr");
        let parse_result = self.read_tar_stream(BufReader::new(stdout), archive, options);
        let mut err_bytes = Vec::new();
        let _ = stderr.read_to_end(&mut err_bytes);
        let status = child
            .wait()
            .with_context(|| format!("waiting for zstd on {}", archive.display()))?;
        match parse_result {
            Err(err) => {
                // Only prefer zstd's error when zstd itself failed to decompress (non-SIGPIPE
                // with stderr output); early tar/JSON errors close stdout and may SIGPIPE zstd.
                if !status.success() && !is_sigpipe(status) && !err_bytes.is_empty() {
                    return Err(zstd_error(archive, status, &err_bytes));
                }
                return Err(err);
            }
            Ok(()) if !status.success() => return Err(zstd_error(archive, status, &err_bytes)),
            Ok(()) => {}
        }
        Ok(())
    }

    fn record_reply_sequence(
        &mut self,
        key: String,
        parsed: impl IntoIterator<Item = Option<Value>>,
    ) {
        self.directories += 1;
        let mut sequence: Vec<Value> = vec![];
        for item in parsed {
            self.replies += 1;
            match item {
                None => self.unsettled += 1,
                Some(value) if sequence.last() != Some(&value) => sequence.push(value),
                Some(_) => {}
            }
        }
        self.keys.entry(key).or_default().push(sequence);
    }

    fn read_tar_stream(
        &mut self,
        mut reader: impl Read,
        archive: &Path,
        options: &Options,
    ) -> Result<()> {
        let mut archived_top_dirs: BTreeSet<String> = BTreeSet::new();
        let mut dir_replies: BTreeMap<String, Vec<ArchivedReply>> = BTreeMap::new();
        let mut next_long_name: Option<String> = None;
        let mut next_pax_path: Option<String> = None;
        let mut next_pax_size: Option<u64> = None;
        let mut header = [0u8; 512];

        loop {
            match read_tar_block(&mut reader, &mut header, archive)? {
                TarBlock::Eof => break,
                TarBlock::Zero => continue,
                TarBlock::Header => {}
            }
            verify_tar_checksum(&header, archive)?;
            let typeflag = header[156];
            let raw_size = parse_tar_size(&header[124..136], archive)?;
            let size = next_pax_size.take().unwrap_or(raw_size);
            let pad = (512 - (size % 512)) % 512;

            match typeflag {
                b'L' => {
                    let bytes = read_exact_vec(&mut reader, size, archive)?;
                    skip_exact(&mut reader, pad, archive)?;
                    let trimmed = bytes.split(|&b| b == 0).next().unwrap_or(&bytes);
                    next_long_name =
                        Some(String::from_utf8(trimmed.to_vec()).with_context(|| {
                            format!("{}: non-UTF-8 GNU long name", archive.display())
                        })?);
                    continue;
                }
                b'x' => {
                    let bytes = read_exact_vec(&mut reader, size, archive)?;
                    skip_exact(&mut reader, pad, archive)?;
                    parse_pax_records(&bytes, archive, &mut next_pax_path, &mut next_pax_size)?;
                    continue;
                }
                b'g' => {
                    skip_exact(&mut reader, size + pad, archive)?;
                    continue;
                }
                _ => {}
            }

            let raw_path = next_pax_path
                .take()
                .or_else(|| next_long_name.take())
                .unwrap_or_else(|| parse_ustar_path(&header));
            let components = normalize_archive_path(&raw_path, archive)?;

            match typeflag {
                b'1' | b'2' => {
                    bail!("{}: refusing link entry '{}'", archive.display(), raw_path);
                }
                b'5' => {
                    if let Some(top) = components.first() {
                        archived_top_dirs.insert(top.clone());
                    }
                    skip_exact(&mut reader, size + pad, archive)?;
                }
                b'0' | 0 => {
                    if components.len() >= 2 {
                        archived_top_dirs.insert(components[0].clone());
                        let filename = &components[components.len() - 1];
                        if let Some(n) = request(filename) {
                            let bytes = read_exact_vec(&mut reader, size, archive)?;
                            skip_exact(&mut reader, pad, archive)?;
                            let label = format!("{}:{}", archive.display(), components.join("/"));
                            let value = parse_reply(&bytes, &label, options)?;
                            let dir_path = components[..components.len() - 1].join("/");
                            dir_replies
                                .entry(dir_path)
                                .or_default()
                                .push(ArchivedReply {
                                    request: n,
                                    filename: filename.clone(),
                                    value,
                                });
                            continue;
                        }
                    }
                    skip_exact(&mut reader, size + pad, archive)?;
                }
                _ => {
                    skip_exact(&mut reader, size + pad, archive)?;
                }
            }
        }

        let mut top_dirs_with_replies: BTreeSet<String> = BTreeSet::new();
        for (dir_path, mut replies) in dir_replies {
            replies.sort_by(|a, b| {
                a.request
                    .cmp(&b.request)
                    .then_with(|| a.filename.cmp(&b.filename))
            });
            let mut parts = dir_path.split('/');
            let first = parts.next().expect("non-empty dir_path");
            top_dirs_with_replies.insert(first.to_string());
            let mut key = test_name(first).to_string();
            for rest in parts {
                key.push('/');
                key.push_str(rest);
            }
            self.record_reply_sequence(key, replies.into_iter().map(|r| r.value));
        }
        for top in archived_top_dirs {
            if !top_dirs_with_replies.contains(&top) {
                self.without_replies += 1;
            }
        }
        Ok(())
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
            let mut parsed = Vec::with_capacity(replies.len());
            for (_, path) in &replies {
                parsed.push(read_reply(path, options)?);
            }
            self.record_reply_sequence(key.to_string(), parsed);
        }
        for sub in subdirectories(dir)? {
            self.read_tree(&sub, &format!("{key}/{}", file_name(&sub)), options)?;
        }
        Ok(())
    }
}

enum TarBlock {
    Eof,
    Zero,
    Header,
}

fn read_tar_block(reader: &mut impl Read, buf: &mut [u8; 512], archive: &Path) -> Result<TarBlock> {
    let mut read = 0;
    while read < 512 {
        let n = reader
            .read(&mut buf[read..])
            .with_context(|| format!("reading {}", archive.display()))?;
        if n == 0 {
            if read == 0 {
                return Ok(TarBlock::Eof);
            }
            bail!("{}: truncated tar header", archive.display());
        }
        read += n;
    }
    if buf.iter().all(|&b| b == 0) {
        Ok(TarBlock::Zero)
    } else {
        Ok(TarBlock::Header)
    }
}

fn verify_tar_checksum(header: &[u8; 512], archive: &Path) -> Result<()> {
    let expected = parse_octal(&header[148..156], archive)?;
    let mut unsigned_sum: u64 = 0;
    let mut signed_sum: i64 = 0;
    for (i, &b) in header.iter().enumerate() {
        let byte = if (148..156).contains(&i) { b' ' } else { b };
        unsigned_sum += u64::from(byte);
        signed_sum += i64::from(byte as i8);
    }
    if unsigned_sum != expected && signed_sum != expected as i64 {
        bail!("{}: invalid tar header checksum", archive.display());
    }
    Ok(())
}

fn parse_octal(field: &[u8], archive: &Path) -> Result<u64> {
    let trimmed = std::str::from_utf8(field)
        .with_context(|| format!("{}: non-UTF-8 tar numeric field", archive.display()))?
        .trim_matches(|c: char| c == '\0' || c == ' ');
    if trimmed.is_empty() {
        return Ok(0);
    }
    u64::from_str_radix(trimmed, 8)
        .with_context(|| format!("{}: invalid octal value '{trimmed}'", archive.display()))
}

fn parse_tar_size(field: &[u8], archive: &Path) -> Result<u64> {
    if field.first().is_some_and(|&b| b & 0x80 != 0) {
        let mut value: u64 = 0;
        for &b in &field[1..] {
            value = value
                .checked_shl(8)
                .ok_or_else(|| anyhow::anyhow!("{}: tar size overflow", archive.display()))?
                | u64::from(b);
        }
        return Ok(value);
    }
    parse_octal(field, archive)
}

fn parse_ustar_path(header: &[u8; 512]) -> String {
    let cstr = |slice: &[u8]| -> String {
        let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
        String::from_utf8_lossy(&slice[..end]).into_owned()
    };
    let name = cstr(&header[0..100]);
    if &header[257..263] == b"ustar\0" {
        let prefix = cstr(&header[345..500]);
        if !prefix.is_empty() {
            return format!("{prefix}/{name}");
        }
    }
    name
}

fn parse_pax_records(
    bytes: &[u8],
    archive: &Path,
    path_out: &mut Option<String>,
    size_out: &mut Option<u64>,
) -> Result<()> {
    let mut rest = bytes;
    while !rest.is_empty() {
        let Some(sp) = rest.iter().position(|&b| b == b' ') else {
            bail!("{}: malformed PAX extended header", archive.display());
        };
        let len: usize = std::str::from_utf8(&rest[..sp])
            .with_context(|| format!("{}: invalid PAX length", archive.display()))?
            .parse()
            .with_context(|| format!("{}: invalid PAX length", archive.display()))?;
        if len < sp + 2 || len > rest.len() {
            bail!("{}: truncated PAX record", archive.display());
        }
        let record = &rest[sp + 1..len];
        let record = record.strip_suffix(b"\n").unwrap_or(record);
        if let Some(eq) = record.iter().position(|&b| b == b'=') {
            let key = &record[..eq];
            let val = &record[eq + 1..];
            if key == b"path" {
                *path_out = Some(
                    String::from_utf8(val.to_vec())
                        .with_context(|| format!("{}: non-UTF-8 PAX path", archive.display()))?,
                );
            } else if key == b"size" {
                let s = std::str::from_utf8(val)
                    .with_context(|| format!("{}: invalid PAX size", archive.display()))?;
                *size_out =
                    Some(s.parse().with_context(|| {
                        format!("{}: invalid PAX size '{s}'", archive.display())
                    })?);
            }
        }
        rest = &rest[len..];
    }
    Ok(())
}

fn normalize_archive_path(raw: &str, archive: &Path) -> Result<Vec<String>> {
    if raw.starts_with('/') {
        bail!(
            "{}: refusing absolute archive path '{}'",
            archive.display(),
            raw
        );
    }
    let mut parts = Vec::new();
    for part in raw.split('/') {
        match part {
            "" | "." => continue,
            ".." => bail!(
                "{}: refusing parent traversal in archive path '{}'",
                archive.display(),
                raw
            ),
            other => parts.push(other.to_string()),
        }
    }
    Ok(parts)
}

fn read_exact_vec(reader: &mut impl Read, size: u64, archive: &Path) -> Result<Vec<u8>> {
    let len = usize::try_from(size)
        .with_context(|| format!("{}: tar entry too large ({size} bytes)", archive.display()))?;
    let mut buf = vec![0u8; len];
    reader
        .read_exact(&mut buf)
        .with_context(|| format!("{}: truncated tar entry", archive.display()))?;
    Ok(buf)
}

fn skip_exact(reader: &mut impl Read, size: u64, archive: &Path) -> Result<()> {
    let copied = io::copy(&mut reader.take(size), &mut io::sink())
        .with_context(|| format!("{}: truncated tar entry", archive.display()))?;
    if copied != size {
        bail!("{}: truncated tar entry", archive.display());
    }
    Ok(())
}

/// The reply's compared value, or `None` for an unsettled reply the options skip.
fn read_reply(path: &Path, options: &Options) -> Result<Option<Value>> {
    let bytes = fs::read(path).with_context(|| format!("{}", path.display()))?;
    parse_reply(&bytes, &path.display().to_string(), options)
}

fn parse_reply(bytes: &[u8], label: &str, options: &Options) -> Result<Option<Value>> {
    let reply: Value = serde_json::from_slice(bytes).with_context(|| label.to_string())?;
    // Every reply is checked, skipped or not, so a malformed one is never hidden.
    let Some(&Value::Bool(settled)) = reply.get("settled") else {
        bail!("{label}: no settled flag");
    };
    let Some(table @ Value::Object(_)) = reply.get("table") else {
        bail!("{label}: no table");
    };
    let field = &options.field;
    let Some(value) = table.get(field) else {
        bail!("{label}: no table.{field}");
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

pub const USAGE_LINE: &str =
    "cuba-dev native-table-diff RUN_A RUN_B --field NAME [--all-replies] [--list FILE]";

fn parse(args: &[String]) -> Result<(PathBuf, PathBuf, Options, Option<PathBuf>)> {
    let usage = || format!("usage: {USAGE_LINE}");
    let [a, b, rest @ ..] = args else {
        bail!("{}", usage());
    };
    let (mut field, mut all_replies, mut list) = (None, false, None);
    let mut rest = rest.iter();
    while let Some(flag) = rest.next() {
        match flag.as_str() {
            "--field" => field = Some(rest.next().with_context(usage)?.clone()),
            "--list" => list = Some(PathBuf::from(rest.next().with_context(usage)?)),
            "--all-replies" => all_replies = true,
            _ => bail!("{}", usage()),
        }
    }
    // A field is required (#578), refused before the list or either run is read.
    let Some(field) = field else {
        bail!("a field is required: pass --field NAME\n{}", usage());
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
