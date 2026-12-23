//! `cuba-dev prune-verification`: bounds local verification disk usage while protecting active,
//! baseline, handoff-cited, and latest passing runs (#637).

use anyhow::{Context, Result, bail};
use std::{
    collections::BTreeSet,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, SystemTime},
};

#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

pub const PASSING_SHARD_CEILING_BYTES: u64 = 100 * 1024 * 1024;
pub const STEADY_STATE_CEILING_BYTES: u64 = 15 * 1024 * 1024 * 1024;
const MAX_HANDOFF_SCAN_BYTES: u64 = 2 * 1024 * 1024;
/// Pictures, models and fonts kept beside handoffs. They cite nothing, and are most of the bytes
/// there. Any other file is read as text, whatever it holds.
const ART_EXTENSIONS: [&str; 8] = [
    "png",
    "jpg",
    "gif",
    "glb",
    "blend",
    "ttf",
    "figcraft",
    "vectorcraft",
];
pub const USAGE_LINE: &str = "cuba-dev prune-verification [--apply] [--native-shards-only] [--include-failed] [--branch NAME] [--older-than-days N] [--root DIR] [--shards-dir DIR] [--handoffs DIR] [--repo DIR] [--current-branch NAME]";

#[derive(Clone)]
pub enum ActiveServices {
    QuerySystemd,
    #[cfg(test)]
    Known(BTreeSet<String>),
    #[cfg(test)]
    Unavailable,
}

pub struct Options {
    pub apply: bool,
    pub native_shards_only: bool,
    pub include_failed: bool,
    /// Evaluate only this branch's focused runs, `native/<branch>`.
    pub branch: Option<String>,
    pub older_than_days: u64,
    pub root: Option<PathBuf>,
    pub shards_dir: Option<PathBuf>,
    pub handoffs: Option<PathBuf>,
    pub repo: PathBuf,
    pub current_branch: Option<String>,
    pub active_services: ActiveServices,
    pub now: SystemTime,
    pub passing_shard_ceiling: u64,
    pub steady_state_ceiling: u64,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            apply: false,
            native_shards_only: false,
            include_failed: false,
            branch: None,
            older_than_days: 7,
            root: None,
            shards_dir: None,
            handoffs: None,
            repo: PathBuf::from("."),
            current_branch: None,
            active_services: ActiveServices::QuerySystemd,
            now: SystemTime::now(),
            passing_shard_ceiling: PASSING_SHARD_CEILING_BYTES,
            steady_state_ceiling: STEADY_STATE_CEILING_BYTES,
        }
    }
}

struct KeptPassingShard {
    name: String,
    size: u64,
    keep_captures: bool,
}

#[derive(Default)]
struct HandoffRefs {
    run_ids: BTreeSet<String>,
    /// The focused runs on disk, `native/<branch>/<run>`, by directory name.
    focused_runs: BTreeSet<String>,
    /// Those of them a handoff names, in a path or alone.
    cited_focused_runs: BTreeSet<String>,
    /// Branches cited as `native/<branch>` where no run on disk is named after it.
    wholly_cited_branches: BTreeSet<String>,
}

impl HandoffRefs {
    /// Whether a handoff names this focused run's directory.
    fn cites_run(&self, run: &Path) -> bool {
        run.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| self.cited_focused_runs.contains(name))
    }
}

struct ShardEntry {
    name: String,
    path: PathBuf,
    size: u64,
    mtime: SystemTime,
    passed: bool,
    has_exit: bool,
    revision: Option<String>,
    branch: Option<String>,
    keep_captures: bool,
    pinned: bool,
}

enum Decision {
    Keep(String),
    Prune(String),
}

struct ActionRow {
    display: String,
    path: PathBuf,
    size: u64,
    decision: Decision,
}

fn parse(args: &[String]) -> Result<Option<Options>> {
    let usage = || format!("usage: {USAGE_LINE}");
    let mut opts = Options::default();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(None),
            "--apply" => opts.apply = true,
            "--native-shards-only" => opts.native_shards_only = true,
            "--include-failed" => opts.include_failed = true,
            "--branch" => opts.branch = Some(iter.next().with_context(usage)?.clone()),
            "--older-than-days" => {
                let raw = iter.next().with_context(usage)?;
                opts.older_than_days = raw.parse().with_context(|| {
                    format!("--older-than-days expects a non-negative integer, got '{raw}'")
                })?;
            }
            "--root" => opts.root = Some(PathBuf::from(iter.next().with_context(usage)?)),
            "--shards-dir" => {
                opts.shards_dir = Some(PathBuf::from(iter.next().with_context(usage)?))
            }
            "--handoffs" => opts.handoffs = Some(PathBuf::from(iter.next().with_context(usage)?)),
            "--repo" => opts.repo = PathBuf::from(iter.next().with_context(usage)?),
            "--current-branch" => {
                opts.current_branch = Some(iter.next().with_context(usage)?.clone())
            }
            other => bail!("unknown argument '{other}'\n{}", usage()),
        }
    }
    if opts.native_shards_only && opts.include_failed {
        bail!("--include-failed cannot be combined with --native-shards-only");
    }
    if opts.branch.is_some() && (opts.native_shards_only || opts.include_failed) {
        bail!("--branch cannot be combined with --native-shards-only or --include-failed");
    }
    Ok(Some(opts))
}

fn git_output(repo: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn git_is_ancestor(repo: &Path, rev: &str, target: &str) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["merge-base", "--is-ancestor", rev, target])
        .output()
        .is_ok_and(|o| o.status.success())
}

fn main_checkout_root(repo: &Path) -> Result<PathBuf> {
    let common = git_output(
        repo,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )
    .with_context(|| format!("could not resolve git common dir from {}", repo.display()))?;
    Path::new(&common)
        .parent()
        .map(Path::to_path_buf)
        .with_context(|| format!("git common dir {common} has no parent"))
}

fn main_ref(repo: &Path) -> Option<String> {
    if git_output(
        repo,
        &["rev-parse", "--verify", "--quiet", "refs/heads/main"],
    )
    .is_some()
    {
        Some("refs/heads/main".into())
    } else if git_output(
        repo,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            "refs/remotes/origin/main",
        ],
    )
    .is_some()
    {
        Some("refs/remotes/origin/main".into())
    } else {
        None
    }
}

fn query_active_systemd_units() -> Option<BTreeSet<String>> {
    let output = Command::new("systemctl")
        .args([
            "--user",
            "list-units",
            "--type=service",
            "--state=active,activating",
            "--no-legend",
            "--plain",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let mut units = BTreeSet::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        if let Some(unit) = line.split_whitespace().next() {
            units.insert(unit.to_string());
        }
    }
    Some(units)
}

fn entry_size(meta: &fs::Metadata) -> u64 {
    #[cfg(unix)]
    {
        meta.blocks().saturating_mul(512)
    }
    #[cfg(not(unix))]
    {
        meta.len()
    }
}

fn disk_bytes(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    if meta.file_type().is_symlink() {
        return entry_size(&meta);
    }
    let mut total = entry_size(&meta);
    if meta.is_dir()
        && let Ok(entries) = fs::read_dir(path)
    {
        for entry in entries.flatten() {
            total = total.saturating_add(disk_bytes(&entry.path()));
        }
    }
    total
}

fn latest_mtime(dir: &Path) -> SystemTime {
    let mut latest = fs::symlink_metadata(dir)
        .and_then(|m| m.modified())
        .unwrap_or(SystemTime::UNIX_EPOCH);
    for child in ["exit", "run.log"] {
        if let Ok(m) = fs::symlink_metadata(dir.join(child)).and_then(|m| m.modified())
            && m > latest
        {
            latest = m;
        }
    }
    latest
}

fn is_token_char(b: u8) -> bool {
    b.is_ascii_alphanumeric()
}

fn is_branch_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.')
}

fn scan_text_for_refs(text: &str, refs: &mut HandoffRefs) {
    let bytes = text.as_bytes();
    for prefix in ["native-shards.", "check.", "native-diagnosis."] {
        let mut offset = 0;
        while let Some(pos) = text[offset..].find(prefix) {
            let start = offset + pos;
            let mut end = start + prefix.len();
            while end < bytes.len() && is_token_char(bytes[end]) {
                end += 1;
            }
            if end > start + prefix.len() {
                refs.run_ids.insert(text[start..end].to_string());
            }
            offset = end.max(start + 1);
        }
    }
    // `ci-<number>.<suffix>`
    let mut offset = 0;
    while let Some(pos) = text[offset..].find("ci-") {
        let start = offset + pos;
        let mut i = start + 3;
        let digits_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i > digits_start && i < bytes.len() && bytes[i] == b'.' {
            i += 1;
            let suf_start = i;
            while i < bytes.len() && is_token_char(bytes[i]) {
                i += 1;
            }
            if i > suf_start {
                refs.run_ids.insert(text[start..i].to_string());
            }
        }
        offset = i.max(start + 1);
    }
    // A focused run, wherever its name or its ending stands: in a path, alone, or in a longer
    // file name. Its characters are all branch characters, so one word holds all of it.
    if let Some(shortest) = refs
        .focused_runs
        .iter()
        .map(|run| run_ending(run).len())
        .min()
    {
        for word in bytes
            .split(|b| !is_branch_char(*b))
            .filter(|word| word.len() >= shortest)
            .filter_map(|word| std::str::from_utf8(word).ok())
        {
            for run in &refs.focused_runs {
                if word.contains(run_ending(run)) {
                    refs.cited_focused_runs.insert(run.clone());
                }
            }
        }
    }
    // `native/<branch>` with no run on disk after it, such as `native/<branch>/` or a glob,
    // cites the whole branch.
    let marker = "native/";
    let mut offset = 0;
    while let Some(pos) = text[offset..].find(marker) {
        let start = offset + pos + marker.len();
        let branch = leading_name(&text[start..]);
        offset = start + branch.len();
        let run = text[offset..].strip_prefix('/').map_or("", leading_name);
        if !branch.is_empty() && !refs.focused_runs.contains(run) {
            refs.wholly_cited_branches.insert(branch.to_string());
        }
    }
}

/// The branch or run name `text` starts with, without the full stop that ends a sentence.
fn leading_name(text: &str) -> &str {
    let end = text
        .bytes()
        .position(|b| !is_branch_char(b))
        .unwrap_or(text.len());
    text[..end].trim_end_matches('.')
}

/// The `HHMMSS-XXXXXX` that ends a run's name, which handoffs shorten it to, as in
/// `…-085533-D17ung`; the whole name where it ends otherwise.
fn run_ending(run: &str) -> &str {
    let mut parts = run.rsplit('-');
    match (parts.next(), parts.next()) {
        (Some(id), Some(time))
            if id.len() == 6 && time.len() == 6 && time.bytes().all(|b| b.is_ascii_digit()) =>
        {
            &run[run.len() - "HHMMSS-XXXXXX".len()..]
        }
        _ => run,
    }
}

/// The names of the run directories under each `native/<branch>`.
fn focused_run_names(native_dir: &Path) -> BTreeSet<String> {
    child_dirs(native_dir)
        .iter()
        .flat_map(|branch| child_dirs(branch))
        .filter_map(|run| Some(run.file_name()?.to_string_lossy().into_owned()))
        .collect()
}

/// The directories in `dir`, symlinks excluded, in name order.
fn child_dirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path())
        .collect();
    dirs.sort();
    dirs
}

fn is_art(path: &Path) -> bool {
    path.extension().is_some_and(|extension| {
        ART_EXTENSIONS
            .iter()
            .any(|art| extension.eq_ignore_ascii_case(art))
    })
}

fn scan_handoffs(dir: &Path, refs: &mut HandoffRefs) {
    let Ok(meta) = fs::symlink_metadata(dir) else {
        return;
    };
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(m) = fs::symlink_metadata(&path) else {
            continue;
        };
        if m.file_type().is_symlink() {
            continue;
        }
        if m.is_dir() {
            scan_handoffs(&path, refs);
        } else if m.is_file()
            && m.len() <= MAX_HANDOFF_SCAN_BYTES
            && !is_art(&path)
            && let Ok(bytes) = fs::read(&path)
        {
            let text = String::from_utf8_lossy(&bytes);
            scan_text_for_refs(&text, refs);
        }
    }
}

/// Returns true if `dir` or any non-symlink descendant directory contains a `.keep` marker.
fn contains_keep_marker(dir: &Path) -> bool {
    let Ok(meta) = fs::symlink_metadata(dir) else {
        return false;
    };
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return false;
    }
    if fs::symlink_metadata(dir.join(".keep")).is_ok() {
        return true;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if let Ok(m) = fs::symlink_metadata(&path)
            && !m.file_type().is_symlink()
            && m.is_dir()
            && contains_keep_marker(&path)
        {
            return true;
        }
    }
    false
}

fn push_symlink_skip(
    rows: &mut Vec<ActionRow>,
    display: String,
    path: PathBuf,
    meta: &fs::Metadata,
) {
    rows.push(ActionRow {
        display,
        path,
        size: entry_size(meta),
        decision: Decision::Keep("symlink (skipped)".into()),
    });
}

fn read_shard_entry(path: &Path, name: String) -> ShardEntry {
    let size = disk_bytes(path);
    let mtime = latest_mtime(path);
    let exit_text = fs::read_to_string(path.join("exit")).ok();
    let has_exit = exit_text.is_some();
    let exit_zero = exit_text.as_deref().is_some_and(|s| s.trim() == "0");
    let log_text = fs::read_to_string(path.join("run.log")).unwrap_or_default();
    let mut passed_line = false;
    let mut revision = None;
    let mut branch = None;
    let mut keep_captures = false;
    for line in log_text.lines() {
        if revision.is_none()
            && let Some(r) = line.strip_prefix("revision: ")
        {
            revision = Some(r.trim().to_string());
        } else if branch.is_none()
            && let Some(b) = line.strip_prefix("branch: ")
        {
            branch = Some(b.trim().to_string());
        } else if line == "keep captures: true" {
            keep_captures = true;
        } else if line == "All three native shards passed." {
            passed_line = true;
        }
    }
    let pinned = contains_keep_marker(path);
    ShardEntry {
        name,
        path: path.to_path_buf(),
        size,
        mtime,
        passed: exit_zero && passed_line,
        has_exit,
        revision,
        branch,
        keep_captures,
        pinned,
    }
}

fn is_named_baseline_top(name: &str, path: &Path) -> bool {
    // Run containers (`native-shards/`, `native/`, `check-passes/`) hold routine verification
    // outputs; pinning one child run with `.keep` must never exclude the whole container from
    // the steady-state EVID-8 ceiling.
    if matches!(name, "native-shards" | "native" | "check-passes") {
        return false;
    }
    name == "issue-309" || contains_keep_marker(path)
}

fn is_stale_top_dir(name: &str) -> bool {
    name.starts_with("check.")
        || name.starts_with("native-diagnosis.")
        || (name.starts_with("ci-") && name.contains('.'))
}

fn active_service_for_top(name: &str) -> Option<String> {
    if name.starts_with("check.") || (name.starts_with("ci-") && name.contains('.')) {
        Some(format!("cuba-{name}.service"))
    } else {
        None
    }
}

fn is_older_than(mtime: SystemTime, now: SystemTime, days: u64) -> bool {
    let threshold = Duration::from_secs(days.saturating_mul(86_400));
    now.duration_since(mtime).is_ok_and(|age| age >= threshold)
}

fn format_size(bytes: u64) -> String {
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    const KIB: f64 = 1024.0;
    let b = bytes as f64;
    if b >= GIB {
        format!("{:.2} GiB", b / GIB)
    } else if b >= MIB {
        format!("{:.1} MiB", b / MIB)
    } else if b >= KIB {
        format!("{:.1} KiB", b / KIB)
    } else {
        format!("{bytes} B")
    }
}

fn sanitize_branch(branch: &str) -> String {
    branch.replace('/', "-")
}

fn worktree_branches(repo: &Path) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    let Some(out) = git_output(repo, &["worktree", "list", "--porcelain"]) else {
        return set;
    };
    for line in out.lines() {
        if let Some(branch) = line.strip_prefix("branch refs/heads/") {
            set.insert(sanitize_branch(branch));
        }
    }
    set
}

fn unmerged_local_branches(repo: &Path, main_ref: Option<&str>) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    let Some(out) = git_output(
        repo,
        &["for-each-ref", "--format=%(refname:short)", "refs/heads"],
    ) else {
        return set;
    };
    for branch in out.lines().filter(|l| !l.is_empty()) {
        if branch == "main" {
            continue;
        }
        let merged = main_ref.is_some_and(|m| git_is_ancestor(repo, branch, m));
        if !merged {
            set.insert(sanitize_branch(branch));
        }
    }
    set
}

pub fn execute(options: &Options, out: &mut impl Write) -> Result<()> {
    let main_root = if options.root.is_none() || options.handoffs.is_none() {
        Some(main_checkout_root(&options.repo)?)
    } else {
        None
    };
    let root = options
        .root
        .clone()
        .unwrap_or_else(|| main_root.as_ref().unwrap().join("local/verification"));
    let shards_dir = options
        .shards_dir
        .clone()
        .unwrap_or_else(|| root.join("native-shards"));
    let handoffs_dir = options
        .handoffs
        .clone()
        .unwrap_or_else(|| main_root.as_ref().unwrap().join("local/handoffs"));

    let native_dir = root.join("native");
    let only_branch = options.branch.as_deref().map(sanitize_branch);
    if let Some(branch) = &only_branch
        && !native_dir.join(branch).is_dir()
    {
        bail!(
            "no focused runs under {}",
            native_dir.join(branch).display()
        );
    }

    let mut handoff_refs = HandoffRefs::default();
    if !options.native_shards_only {
        handoff_refs.focused_runs = focused_run_names(&native_dir);
    }
    scan_handoffs(&handoffs_dir, &mut handoff_refs);

    let (active_units, systemd_available) = match &options.active_services {
        #[cfg(test)]
        ActiveServices::Known(units) => (units.clone(), true),
        #[cfg(test)]
        ActiveServices::Unavailable => (BTreeSet::new(), false),
        ActiveServices::QuerySystemd => match query_active_systemd_units() {
            Some(units) => (units, true),
            None => (BTreeSet::new(), false),
        },
    };

    let main_ref_name = main_ref(&options.repo);
    let current_branch = options
        .current_branch
        .clone()
        .or_else(|| git_output(&options.repo, &["branch", "--show-current"]))
        .filter(|b| !b.is_empty());
    let head_rev = git_output(&options.repo, &["rev-parse", "--verify", "--quiet", "HEAD"]);

    let mut rows: Vec<ActionRow> = Vec::new();
    let mut kept_passing_shards: Vec<KeptPassingShard> = Vec::new();

    // 1. Evaluate `native-shards.*` entries.
    if only_branch.is_none()
        && let Ok(entries) = fs::read_dir(&shards_dir)
    {
        let mut shard_entries: Vec<ShardEntry> = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.file_type().is_symlink() {
                push_symlink_skip(&mut rows, format!("native-shards/{name}"), path, &meta);
                continue;
            }
            if !meta.is_dir() || !name.starts_with("native-shards.") {
                continue;
            }
            shard_entries.push(read_shard_entry(&path, name));
        }

        // Sort newest-first so latest passing runs are picked deterministically.
        shard_entries.sort_by(|a, b| b.mtime.cmp(&a.mtime).then_with(|| b.name.cmp(&a.name)));

        let is_active_shard = |name: &str| active_units.contains(&format!("{name}.service"));

        let latest_main: Option<String> = main_ref_name.as_deref().and_then(|mref| {
            shard_entries
                .iter()
                .find(|e| {
                    e.passed
                        && !is_active_shard(&e.name)
                        && e.revision
                            .as_deref()
                            .is_some_and(|r| git_is_ancestor(&options.repo, r, mref))
                })
                .map(|e| e.name.clone())
        });

        let latest_current_branch: Option<String> = current_branch
            .as_deref()
            .filter(|&b| b != "main" && b != "detached")
            .and_then(|branch| {
                shard_entries
                    .iter()
                    .find(|e| {
                        e.passed
                            && !is_active_shard(&e.name)
                            && (e.branch.as_deref() == Some(branch)
                                || (head_rev.is_some() && e.revision == head_rev))
                    })
                    .map(|e| e.name.clone())
            });

        for entry in shard_entries {
            let display = format!("native-shards/{}", entry.name);
            let decision = if is_active_shard(&entry.name) {
                Decision::Keep("active systemd service".into())
            } else if !entry.has_exit && !systemd_available {
                Decision::Keep("no exit record (systemd unavailable)".into())
            } else if entry.pinned {
                Decision::Keep("pinned by .keep".into())
            } else if handoff_refs.run_ids.contains(&entry.name) {
                Decision::Keep("cited in local/handoffs/".into())
            } else if !entry.passed {
                if options.include_failed
                    && !options.native_shards_only
                    && is_older_than(entry.mtime, options.now, options.older_than_days)
                {
                    Decision::Prune(format!(
                        "failing/incomplete run older than {}d (--include-failed)",
                        options.older_than_days
                    ))
                } else {
                    Decision::Keep("failing/incomplete run".into())
                }
            } else if latest_main.as_deref() == Some(entry.name.as_str()) {
                Decision::Keep("latest passing main run".into())
            } else if latest_current_branch.as_deref() == Some(entry.name.as_str()) {
                Decision::Keep(format!(
                    "latest passing run for branch {}",
                    current_branch.as_deref().unwrap_or("current")
                ))
            } else {
                Decision::Prune("superseded passing shard run".into())
            };

            if matches!(decision, Decision::Keep(_)) && entry.passed {
                kept_passing_shards.push(KeptPassingShard {
                    name: entry.name.clone(),
                    size: entry.size,
                    keep_captures: entry.keep_captures,
                });
            }
            rows.push(ActionRow {
                display,
                path: entry.path,
                size: entry.size,
                decision,
            });
        }
    }

    // 2. Evaluate focused `local/verification/native/<branch>/` and stale top-level dirs.
    if !options.native_shards_only {
        if let Ok(entries) = fs::read_dir(&native_dir) {
            let active_wt = worktree_branches(&options.repo);
            let unmerged = unmerged_local_branches(&options.repo, main_ref_name.as_deref());
            let mut sub_entries: Vec<_> = entries.flatten().collect();
            sub_entries.sort_by_key(|e| e.file_name());
            for entry in sub_entries {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().into_owned();
                if only_branch.as_ref().is_some_and(|only| *only != name) {
                    continue;
                }
                let Ok(meta) = fs::symlink_metadata(&path) else {
                    continue;
                };
                let display = format!("native/{name}");
                if meta.file_type().is_symlink() {
                    push_symlink_skip(&mut rows, display, path, &meta);
                    continue;
                }
                if !meta.is_dir() {
                    continue;
                }
                let size = disk_bytes(&path);
                let mtime = latest_mtime(&path);
                let by_age = name.starts_with("timing-") || name == "detached";
                let pinned = if by_age {
                    contains_keep_marker(&path)
                } else {
                    fs::symlink_metadata(path.join(".keep")).is_ok()
                };
                let decision = if pinned {
                    Decision::Keep("pinned by .keep".into())
                } else if handoff_refs.wholly_cited_branches.contains(&name)
                    // A folder pruned by age goes whole, so one cited run keeps all of it.
                    || by_age && child_dirs(&path).iter().any(|run| handoff_refs.cites_run(run))
                {
                    Decision::Keep("cited in local/handoffs/".into())
                } else if name.starts_with("timing-") {
                    if is_older_than(mtime, options.now, options.older_than_days) {
                        Decision::Prune(format!(
                            "stale timing dir older than {}d",
                            options.older_than_days
                        ))
                    } else {
                        Decision::Keep("recent timing dir".into())
                    }
                } else if name == "detached" {
                    if is_older_than(mtime, options.now, options.older_than_days) {
                        Decision::Prune(format!(
                            "detached run older than {}d",
                            options.older_than_days
                        ))
                    } else {
                        Decision::Keep("recent detached run".into())
                    }
                } else if active_wt.contains(&name) {
                    Decision::Keep("active worktree branch".into())
                } else if unmerged.contains(&name) {
                    Decision::Keep("unmerged local branch".into())
                } else {
                    // Each run on its own. A kept run also keeps the loose files beside it.
                    let runs = focused_run_rows(&path, &display, &handoff_refs);
                    if runs
                        .iter()
                        .any(|run| matches!(run.decision, Decision::Keep(_)))
                    {
                        rows.extend(runs);
                        continue;
                    }
                    Decision::Prune("merged or gone branch".into())
                };
                rows.push(ActionRow {
                    display,
                    path,
                    size,
                    decision,
                });
            }
        }

        if only_branch.is_none()
            && let Ok(entries) = fs::read_dir(&root)
        {
            let mut top_entries: Vec<_> = entries.flatten().collect();
            top_entries.sort_by_key(|e| e.file_name());
            for entry in top_entries {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().into_owned();
                if !is_stale_top_dir(&name) {
                    continue;
                }
                let Ok(meta) = fs::symlink_metadata(&path) else {
                    continue;
                };
                if meta.file_type().is_symlink() {
                    push_symlink_skip(&mut rows, name, path, &meta);
                    continue;
                }
                if !meta.is_dir() {
                    continue;
                }
                let size = disk_bytes(&path);
                let mtime = latest_mtime(&path);
                let pinned = contains_keep_marker(&path);
                let has_exit = fs::symlink_metadata(path.join("exit")).is_ok();
                let active =
                    active_service_for_top(&name).is_some_and(|unit| active_units.contains(&unit));
                let decision = if active {
                    Decision::Keep("active systemd service".into())
                } else if !has_exit && !systemd_available {
                    Decision::Keep("no exit record (systemd unavailable)".into())
                } else if pinned {
                    Decision::Keep("pinned by .keep".into())
                } else if handoff_refs.run_ids.contains(&name) {
                    Decision::Keep("cited in local/handoffs/".into())
                } else if !is_older_than(mtime, options.now, options.older_than_days) {
                    Decision::Keep(format!("newer than {}d", options.older_than_days))
                } else {
                    Decision::Prune(format!("stale > {}d", options.older_than_days))
                };
                rows.push(ActionRow {
                    display: name,
                    path,
                    size,
                    decision,
                });
            }
        }
    }

    let mode = if options.apply { "apply" } else { "dry-run" };
    writeln!(
        out,
        "prune-verification ({mode}, scope: {}):",
        match &only_branch {
            Some(branch) => format!("native/{branch}"),
            None if options.native_shards_only => "native-shards-only".into(),
            None => "all".into(),
        }
    )?;
    if !systemd_available {
        writeln!(
            out,
            "note: user systemd unavailable; protecting directories without an exit record"
        )?;
    }

    let mut kept_count = 0usize;
    let mut kept_bytes = 0u64;
    let mut pruned_count = 0usize;
    let mut pruned_bytes = 0u64;

    for row in &rows {
        match &row.decision {
            Decision::Keep(reason) => {
                kept_count += 1;
                kept_bytes = kept_bytes.saturating_add(row.size);
                writeln!(
                    out,
                    "  keep  {:>10}  {} ({})",
                    format_size(row.size),
                    row.display,
                    reason
                )?;
            }
            Decision::Prune(reason) => {
                pruned_count += 1;
                pruned_bytes = pruned_bytes.saturating_add(row.size);
                if options.apply {
                    fs::remove_dir_all(&row.path)
                        .with_context(|| format!("removing {}", row.path.display()))?;
                    writeln!(
                        out,
                        "  prune {:>10}  {} ({})",
                        format_size(row.size),
                        row.display,
                        reason
                    )?;
                } else {
                    writeln!(
                        out,
                        "  would-prune {:>10}  {} ({})",
                        format_size(row.size),
                        row.display,
                        reason
                    )?;
                }
            }
        }
    }

    // Compute steady-state and named-baseline totals under `root` after any applied deletions.
    let (steady_state_bytes, baseline_bytes) = measure_verification_totals(&root);
    let effective_steady = if options.apply {
        steady_state_bytes
    } else {
        steady_state_bytes.saturating_sub(pruned_bytes)
    };

    writeln!(
        out,
        "summary: kept {kept_count} ({}), {} {pruned_count} ({})",
        format_size(kept_bytes),
        if options.apply {
            "pruned"
        } else {
            "would prune"
        },
        format_size(pruned_bytes),
    )?;
    writeln!(
        out,
        "EVID-8 totals: steady-state {} (ceiling: {}) [named baselines: {}]",
        format_size(steady_state_bytes),
        format_size(options.steady_state_ceiling),
        format_size(baseline_bytes),
    )?;
    if !options.apply && pruned_bytes > 0 {
        writeln!(
            out,
            "EVID-8 projected after --apply: {}",
            format_size(effective_steady)
        )?;
    }

    for kept in &kept_passing_shards {
        if kept.size > options.passing_shard_ceiling {
            let note = if kept.keep_captures {
                " [keep-captures opt-in]"
            } else {
                ""
            };
            writeln!(
                out,
                "EVID-8 warning: passing shard run {} is {} (ceiling: {}){note}",
                kept.name,
                format_size(kept.size),
                format_size(options.passing_shard_ceiling),
            )?;
        }
    }
    if steady_state_bytes > options.steady_state_ceiling {
        writeln!(
            out,
            "EVID-8 warning: steady-state verification size is {} (ceiling: {})",
            format_size(steady_state_bytes),
            format_size(options.steady_state_ceiling),
        )?;
    }

    Ok(())
}

/// One row for each run directory of a merged or gone branch.
fn focused_run_rows(branch: &Path, display: &str, refs: &HandoffRefs) -> Vec<ActionRow> {
    child_dirs(branch)
        .into_iter()
        .map(|path| {
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let decision = if contains_keep_marker(&path) {
                Decision::Keep("pinned by .keep".into())
            } else if refs.cites_run(&path) {
                Decision::Keep("cited in local/handoffs/".into())
            } else {
                Decision::Prune("uncited run of a merged or gone branch".into())
            };
            ActionRow {
                display: format!("{display}/{name}"),
                size: disk_bytes(&path),
                path,
                decision,
            }
        })
        .collect()
}

fn measure_verification_totals(root: &Path) -> (u64, u64) {
    let mut steady = 0u64;
    let mut baselines = 0u64;
    let Ok(entries) = fs::read_dir(root) else {
        return (0, 0);
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let size = disk_bytes(&path);
        if is_named_baseline_top(&name, &path) {
            baselines = baselines.saturating_add(size);
        } else {
            steady = steady.saturating_add(size);
        }
    }
    (steady, baselines)
}

pub fn run(args: &[String]) -> u8 {
    let opts = match parse(args) {
        Ok(Some(opts)) => opts,
        Ok(None) => {
            println!("usage: {USAGE_LINE}");
            return 0;
        }
        Err(err) => {
            eprintln!("cuba-dev prune-verification: {err:#}");
            return 2;
        }
    };
    match execute(&opts, &mut std::io::stdout()) {
        Ok(()) => 0,
        Err(err) => {
            eprintln!("cuba-dev prune-verification: {err:#}");
            2
        }
    }
}

#[cfg(test)]
#[path = "prune_verification/tests.rs"]
mod tests;
