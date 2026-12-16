//! `cuba-dev`: development commands that the native harness never builds or runs (#575,
//! docs/adr/0005-development-commands-live-in-their-own-crate.md). A new development command
//! that the harness does not run belongs here rather than in `cuba-tools`, whose `seat` and
//! `seat-wait` commands the harness runs.
#[cfg(test)]
mod check_inputs;
mod native_changes;
mod native_table_diff;
mod prune_verification;
mod surface_diff;

use anyhow::{Context, Result, bail};
use std::path::Path;
use unfolded_dev_tools::bevy_version;

const USAGE: &str = "Usage: cuba-dev native-changes REVISION CHANGED_PATHS APP_LIST LIBRARY_LIST NAMES_OUT [CHOICE ...]
       cuba-dev surface-diff BASE CAND [--list FILE]
       cuba-dev native-table-diff RUN_A RUN_B --field NAME [--all-replies] [--list FILE]
       cuba-dev prune-verification [--apply] [--native-shards-only] [--include-failed] [--older-than-days N] [--root DIR] [--shards-dir DIR] [--handoffs DIR] [--repo DIR] [--current-branch NAME]
       cuba-dev bevy-version LOCKFILE

native-changes: for scripts/native --changed-since (docs/agents/native-tests.md, \"Evidence for exact review\"). Reads the repository paths that differ from REVISION and the runner's app and library listings, one name per line in each file. Prints affected regressions, including tests quoting an optional CHOICE, and what it cannot tell. Writes a TARGET<TAB>NAME line to NAMES_OUT for each listed one. Run from the checkout root.

surface-diff: compares two JSONL dumps taken at two revisions (docs/agents/library-tests.md, \"Seat-text parity\"). Each line has a string key, an optional label and a record, or same_as naming an earlier line's key. Pairs records by key and prints the keys found on one side only, then the differing JSON paths, array indices as [*], each with the number of records and up to three different examples. Output stays bounded; every distinct change goes to FILE, by default CAND.diff.txt. Exits 0 when nothing differs, 1 when something does, 2 on any error.

native-table-diff: compares two native runs' recorded seat tables per test, table.NAME (--field is required), settled replies only unless --all-replies (docs/agents/native-timing.md, \"Comparing complete runs\"; the rules are in the native_table_diff module's documentation). FILE, by default RUN_B.table-diff.txt beside RUN_B, holds the complete lists. Shows only that the recorded values match, not the pixels. Exits 0 when nothing differs, 1 when something does, 2 on any error.

prune-verification: dry-run by default; with --apply removes superseded passing native-shards runs, merged/gone-branch focused native runs, and stale check/ci/diagnosis runs while protecting the latest passing main run, current branch's latest passing run, active services, local/handoffs citations, .keep markers, check-passes, and named baselines (docs/agents/parallel-work.md). Reports disk usage against EVID-8 ceilings (100 MiB/passing run, 15 GiB steady-state). Exits 0 on success, 2 on any error.

bevy-version: unfolded-tabletop's shared check (unfolded_dev_tools::bevy_version) that LOCKFILE holds one Bevy version and one wgpu version, with unfolded-tabletop's wgpu-hal patch; scripts/check runs it on Cargo.lock. Prints a summary, or a report naming each problem. Exits 0 when it passes, 1 when it refuses, 2 when LOCKFILE cannot be read.";

fn changed_regressions(args: &[String]) -> Result<u8> {
    let lines = |path: &str| -> Result<Vec<String>> {
        let text = std::fs::read_to_string(path).with_context(|| format!("reading {path}"))?;
        Ok(text
            .lines()
            .filter(|l| !l.is_empty())
            .map(String::from)
            .collect())
    };
    let revision = &args[0];
    let report = native_changes::analyse(
        &native_changes::Git {
            root: Path::new("."),
            revision,
        },
        &lines(&args[1])?,
        &lines(&args[2])?,
        &lines(&args[3])?,
        &args[5..],
    )?;
    print!("{}", native_changes::render(&report, revision));
    std::fs::write(&args[4], native_changes::names(&report))
        .with_context(|| format!("writing {}", args[4]))?;
    Ok(0)
}

fn run() -> Result<u8> {
    let mut args = std::env::args().skip(1);
    let Some(command) = args.next() else {
        bail!("{USAGE}");
    };
    let args: Vec<String> = args.collect();
    match command.as_str() {
        "native-changes" if args.len() >= 5 => changed_regressions(&args),
        // Their own statuses: an error exits 2, not 1, since 1 means differences.
        "surface-diff" => Ok(surface_diff::run(&args)),
        "native-table-diff" => Ok(native_table_diff::run(&args)),
        // Exits 0 on success and 2 on error (usage, git, or filesystem failure).
        "prune-verification" => Ok(prune_verification::run(&args)),
        // The shared check prints its summary or its report and chooses the status.
        "bevy-version" if args.len() == 1 => Ok(bevy_version::run(bevy_version::Args {
            lockfile: args[0].clone().into(),
        })),
        _ => bail!("{USAGE}"),
    }
}

fn main() {
    match run() {
        Ok(status) => std::process::exit(status.into()),
        Err(e) => {
            eprintln!("cuba-dev: {e:#}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_level_usage_matches_subcommand_usage_lines() {
        for (name, line) in [
            ("surface-diff", surface_diff::USAGE_LINE),
            ("native-table-diff", native_table_diff::USAGE_LINE),
            ("prune-verification", prune_verification::USAGE_LINE),
        ] {
            assert!(
                USAGE
                    .lines()
                    .any(|l| l.trim() == line || l.trim() == format!("Usage: {line}")),
                "top-level USAGE in tools/src/main.rs drifted from {name}::{line}"
            );
        }
    }
}
