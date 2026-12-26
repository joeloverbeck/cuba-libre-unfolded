//! `cuba-dev`: development commands that the native harness never builds or runs (#575,
//! docs/adr/0005-development-commands-live-in-their-own-crate.md). A new development command
//! that the harness does not run belongs here rather than in `cuba-tools`, whose `seat` and
//! `seat-wait` commands the harness runs.
mod added_claims;
#[cfg(test)]
mod check_inputs;
mod native_changes;
mod native_table_diff;
mod prune_verification;
mod show_panels;
mod surface_diff;

use anyhow::{Context, Result, bail};
use std::path::Path;
use unfolded_dev_tools::{bevy_version, planted_fault, shared_pins};

fn usage() -> String {
    format!(
        "Usage: cuba-dev native-changes REVISION CHANGED_PATHS APP_LIST LIBRARY_LIST NAMES_OUT [CHOICE ...]
       {}
       {}
       {}
       {}
       {}
       cuba-dev shared-pins MANIFEST ...
       cuba-dev bevy-version LOCKFILE
       cuba-dev plant-fault [OPTION ...] -- COMMAND [ARG ...]
       cuba-dev -h | --help

native-changes: for scripts/native --changed-since (docs/agents/native-tests.md, \"Evidence for exact review\"). Reads the repository paths that differ from REVISION and the runner's app and library listings, one name per line in each file. Prints affected regressions, including tests quoting an optional CHOICE, and what it cannot tell. Writes a TARGET<TAB>NAME line to NAMES_OUT for each listed one. Run from the checkout root.

surface-diff: compares two JSONL dumps taken at two revisions (docs/agents/library-tests.md, \"Seat-text parity\"). Each line has a string key, an optional label and a record, or same_as naming an earlier line's key. Pairs records by key and prints the keys found on one side only, then the differing JSON paths, array indices as [*], each with the number of records and up to three different examples. Output stays bounded; every distinct change goes to FILE, by default CAND.diff.txt. Exits 0 when nothing differs, 1 when something does, 2 on any error.

native-table-diff: compares two native runs' recorded seat tables per test, table.NAME (--field is required), settled replies only unless --all-replies (docs/agents/native-timing.md, \"Comparing complete runs\"; the rules are in the native_table_diff module's documentation). FILE, by default RUN_B.table-diff.txt beside RUN_B, holds the complete lists. Shows only that the recorded values match, not the pixels. Exits 0 when nothing differs, 1 when something does, 2 on any error.

prune-verification: dry-run by default; with --apply removes superseded passing native-shards runs, merged/gone-branch focused native runs, and stale check/ci/diagnosis runs while protecting the latest passing main run, current branch's latest passing run, active services, local/handoffs citations, .keep markers, check-passes, and named baselines (docs/agents/native-runs.md). Reports disk usage against EVID-8 ceilings (100 MiB/passing run, 15 GiB steady-state). Exits 0 on success, 2 on any error.

added-claims: writes to LIST the sentences that the checkout adds to BASE, and those of each FILE, that hold \"every\", \"only\", \"no\" or a like word, each with a place to name what settles it (.claude/skills/implement/SKILL.md, \"What the change claims\"; the words and what it reads are in the added_claims module). Run again, it keeps what was filled in, prints it for a sentence that is gone, and refuses a LIST with a line it cannot place. Exits 0 when every claim is settled, 1 when one is not, 2 on any error.

show-panels: opens each position of LIST on a table of its own with the cuba-libre and cuba-tools of the folder PROGRAMS, prints the words of its whole panel, and keeps its save, settled reply and capture in the new folder EVIDENCE (docs/agents/seat.md, \"Showing panels\"). LIST holds one JSON object on each line. Run from the checkout root. Exits 0 when every position was shown, 1 when one was not, 2 when it refuses to start, 130 when interrupted.

shared-pins: unfolded-tabletop's shared check (unfolded_dev_tools::shared_pins) that every MANIFEST pins that repository, its wgpu-hal patch included, at one full revision; scripts/check runs it on Cargo.toml and tools/Cargo.toml. Prints a summary, or a report naming each problem; pins that disagree are listed by revision, with the lines that declare them. Exits 0 when it passes, 1 when it refuses, 2 when a MANIFEST cannot be read or none is given.

bevy-version: unfolded-tabletop's shared check (unfolded_dev_tools::bevy_version) that LOCKFILE holds one Bevy version and one wgpu version, with unfolded-tabletop's wgpu-hal patch; scripts/check runs it on Cargo.lock. Prints a summary, or a report naming each problem. Exits 0 when it passes, 1 when it refuses, 2 when LOCKFILE cannot be read.

plant-fault: unfolded-tabletop's shared probe (unfolded_dev_tools::planted_fault), which plants a fault in source files, runs COMMAND and restores the files; scripts/breakage runs it and keeps this repository's own rules for it (docs/agents/parallel-work.md, \"Breakage checks\"). `cuba-dev plant-fault --help` gives its options, its refusals and its receipt. Exits 0 when COMMAND fails on the fault, 1 when it passes, 2 with no verdict, 130 when interrupted.",
        surface_diff::USAGE_LINE,
        native_table_diff::USAGE_LINE,
        prune_verification::USAGE_LINE,
        added_claims::USAGE_LINE,
        show_panels::USAGE_LINE,
    )
}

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

fn run_with<I, S, W>(args: I, out: &mut W) -> Result<u8>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
    W: std::io::Write,
{
    let mut args = args.into_iter().map(Into::into);
    let Some(command) = args.next() else {
        bail!("{}", usage());
    };
    let args: Vec<String> = args.collect();
    match command.as_str() {
        "-h" | "--help" if args.is_empty() => {
            writeln!(out, "{}", usage())?;
            Ok(0)
        }
        "native-changes" if args.len() >= 5 => changed_regressions(&args),
        // Their own statuses: an error exits 2, not 1, since 1 means differences.
        "surface-diff" => Ok(surface_diff::run(&args)),
        "native-table-diff" => Ok(native_table_diff::run(&args)),
        // Exits 0 on success and 2 on error (usage, git, or filesystem failure).
        "prune-verification" => Ok(prune_verification::run(&args)),
        // Exits 1 while a claim is open and 2 on error.
        "added-claims" => Ok(added_claims::run(&args)),
        // Exits 1 when a position was not shown, 2 on error and 130 when interrupted.
        "show-panels" => Ok(show_panels::run(&args)),
        // Each shared check prints its summary or its report and chooses the status.
        "shared-pins" => Ok(shared_pins::run(shared_pins::Args {
            manifests: args.iter().map(Into::into).collect(),
        })),
        "bevy-version" if args.len() == 1 => Ok(bevy_version::run(bevy_version::Args {
            lockfile: args[0].clone().into(),
        })),
        _ => bail!("{}", usage()),
    }
}

fn main() {
    // The shared probe reads its own command line: an edit's text need not be UTF-8.
    let mut raw = std::env::args_os().skip(1);
    if raw.next().is_some_and(|command| command == "plant-fault") {
        let args = std::iter::once("cuba-dev plant-fault".into()).chain(raw);
        std::process::exit(planted_fault::run_from(args).into());
    }
    match run_with(std::env::args().skip(1), &mut std::io::stdout()) {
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
        let rendered = usage();
        for (name, line) in [
            ("surface-diff", surface_diff::USAGE_LINE),
            ("native-table-diff", native_table_diff::USAGE_LINE),
            ("prune-verification", prune_verification::USAGE_LINE),
            ("added-claims", added_claims::USAGE_LINE),
            ("show-panels", show_panels::USAGE_LINE),
        ] {
            assert!(
                rendered
                    .lines()
                    .any(|l| l.trim() == line || l.trim() == format!("Usage: {line}")),
                "top-level usage() in tools/src/main.rs drifted from {name}::{line}"
            );
        }
    }

    #[test]
    fn top_level_help_prints_usage_to_stdout_and_exits_zero() {
        for flag in ["-h", "--help"] {
            let mut out = Vec::new();
            let status = run_with([flag], &mut out).expect("help flag should succeed");
            assert_eq!(status, 0, "expected exit 0 for {flag}");
            assert_eq!(
                String::from_utf8(out).expect("utf-8 usage"),
                format!("{}\n", usage())
            );
        }
    }

    #[test]
    fn top_level_usage_errors_for_missing_unknown_or_extra_help_args() {
        for argv in [
            Vec::<&str>::new(),
            vec!["unknown-subcommand"],
            vec!["--help", "extra"],
            vec!["-h", "extra"],
        ] {
            let mut out = Vec::new();
            let err = run_with(argv.iter().copied(), &mut out)
                .expect_err("expected usage error for invalid top-level args");
            assert!(out.is_empty(), "error path must not write to stdout");
            assert_eq!(err.to_string(), usage());
        }
    }

    /// Runs on copies of the two manifests that `scripts/check` gives the command.
    #[test]
    fn shared_pins_refuses_a_pin_that_moved_alone() {
        const OTHER_REVISION: &str = "3121c60b39744f8cd92e46ce3d634d7674897ebb";
        let repository = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("tools/ sits directly under the repository root");
        let read = |path: &str| std::fs::read_to_string(repository.join(path)).expect(path);
        let (game, tools) = (read("Cargo.toml"), read("tools/Cargo.toml"));
        let revision = &tools.split_once("rev = \"").expect("a pin").1[..40];
        let with_moved_pin = |text: &str, package: &str| {
            let declaration = text
                .lines()
                .find(|line| line.starts_with(&format!("{package} = ")))
                .expect(package);
            assert!(declaration.contains(revision), "{declaration}");
            text.replacen(
                declaration,
                &declaration.replace(revision, OTHER_REVISION),
                1,
            )
        };
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let status = |game: &str, tools: &str| {
            let manifests = [("game.toml", game), ("tools.toml", tools)].map(|(name, text)| {
                let path = scratch.path().join(name);
                std::fs::write(&path, text).expect(name);
                path.to_str().expect("a UTF-8 scratch path").to_owned()
            });
            let args = ["shared-pins".to_owned()].into_iter().chain(manifests);
            run_with(args, &mut Vec::new()).expect("the check's own status")
        };

        assert_eq!(status(&game, &tools), 0, "as committed");
        for (package, game, tools) in [
            (
                "unfolded-dev-tools",
                &game,
                &with_moved_pin(&tools, "unfolded-dev-tools"),
            ),
            ("wgpu-hal", &with_moved_pin(&game, "wgpu-hal"), &tools),
            (
                "unfolded-random",
                &with_moved_pin(&game, "unfolded-random"),
                &tools,
            ),
        ] {
            assert_eq!(status(game, tools), 1, "{package} moved alone");
        }
        let none = run_with(["shared-pins"], &mut Vec::new());
        assert_eq!(none.expect("the check's own status"), 2, "no manifest");
    }
}
