use super::*;
use std::{fs, path::Path, process::Command, time::Duration};

fn git(repo: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

fn init_repo(dir: &Path) -> (String, String) {
    git(dir, &["init", "--quiet", "--template="]);
    git(dir, &["branch", "-M", "main"]);
    let commit = |msg: &str| {
        git(
            dir,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
                "-c",
                "commit.gpgSign=false",
                "-c",
                "core.hooksPath=/dev/null",
                "commit",
                "--quiet",
                "--allow-empty",
                "-m",
                msg,
            ],
        );
        git(dir, &["rev-parse", "HEAD"])
    };
    let main_rev = commit("main base");
    git(dir, &["checkout", "--quiet", "-b", "issue-637"]);
    let branch_rev = commit("branch work");
    (main_rev, branch_rev)
}

fn make_shard_run(
    shards_dir: &Path,
    id: &str,
    rev: &str,
    branch: &str,
    passed: bool,
    payload_len: usize,
) {
    let run = shards_dir.join(id);
    fs::create_dir_all(&run).unwrap();
    let log = if passed {
        format!(
            "revision: {rev}\nsuite inputs: abc\nrequested app threads: 4\ncheck live base: true\nbranch: {branch}\nAll three native shards passed.\n"
        )
    } else {
        format!(
            "revision: {rev}\nsuite inputs: abc\nrequested app threads: 4\ncheck live base: true\nbranch: {branch}\nnative shards: shard 2 failed with exit 1\n"
        )
    };
    fs::write(run.join("run.log"), log).unwrap();
    fs::write(run.join("exit"), if passed { "0\n" } else { "1\n" }).unwrap();
    fs::write(run.join("payload.bin"), vec![0u8; payload_len]).unwrap();
}

#[test]
fn dry_run_deletes_nothing_and_apply_prunes_only_unprotected_superseded_runs() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    let (main_rev, branch_rev) = init_repo(&repo);

    let root = repo.join("local/verification");
    let shards = root.join("native-shards");
    let handoffs = repo.join("local/handoffs");
    fs::create_dir_all(&shards).unwrap();
    fs::create_dir_all(&handoffs).unwrap();
    fs::create_dir_all(root.join("issue-309/baseline-record")).unwrap();
    fs::write(root.join("issue-309/baseline-record/keep.txt"), "baseline").unwrap();
    fs::create_dir_all(root.join("check-passes")).unwrap();
    fs::write(root.join("check-passes/abc"), "pass").unwrap();

    // Older passing main run (should be pruned)
    make_shard_run(
        &shards,
        "native-shards.oldMn1",
        &main_rev,
        "main",
        true,
        4096,
    );
    // Newer passing main run (latest passing main -> protected)
    std::thread::sleep(Duration::from_millis(20));
    make_shard_run(
        &shards,
        "native-shards.newMn2",
        &main_rev,
        "main",
        true,
        4096,
    );
    // Older passing branch run cited in handoffs (protected)
    make_shard_run(
        &shards,
        "native-shards.citBr3",
        &branch_rev,
        "issue-637",
        true,
        4096,
    );
    fs::write(
        handoffs.join("issue-637.md"),
        "verified in native-shards.citBr3\n",
    )
    .unwrap();
    // Older passing branch run pinned with .keep (protected)
    make_shard_run(
        &shards,
        "native-shards.kepBr4",
        &branch_rev,
        "issue-637",
        true,
        4096,
    );
    fs::write(shards.join("native-shards.kepBr4/.keep"), "").unwrap();
    // Older passing branch run with no protection (should be pruned)
    make_shard_run(
        &shards,
        "native-shards.oldBr5",
        &branch_rev,
        "issue-637",
        true,
        4096,
    );
    // Newer passing branch run (latest for current branch -> protected)
    std::thread::sleep(Duration::from_millis(20));
    make_shard_run(
        &shards,
        "native-shards.newBr6",
        &branch_rev,
        "issue-637",
        true,
        4096,
    );
    // Failing run (protected by default)
    make_shard_run(
        &shards,
        "native-shards.fail07",
        &branch_rev,
        "issue-637",
        false,
        4096,
    );
    // Active service run (protected even if passing)
    make_shard_run(
        &shards,
        "native-shards.actv08",
        &main_rev,
        "main",
        true,
        4096,
    );

    let mut active = BTreeSet::new();
    active.insert("native-shards.actv08.service".to_string());

    let mut dry_out = Vec::new();
    let dry_opts = Options {
        apply: false,
        native_shards_only: true,
        include_failed: false,
        older_than_days: 7,
        root: Some(root.clone()),
        shards_dir: Some(shards.clone()),
        handoffs: Some(handoffs.clone()),
        repo: repo.clone(),
        current_branch: Some("issue-637".into()),
        active_services: ActiveServices::Known(active.clone()),
        now: SystemTime::now(),
        ..Options::default()
    };
    execute(&dry_opts, &mut dry_out).unwrap();
    let dry_text = String::from_utf8(dry_out).unwrap();
    assert!(dry_text.contains("dry-run"), "{dry_text}");
    assert!(
        shards.join("native-shards.oldMn1").exists(),
        "dry-run must not delete"
    );
    assert!(
        shards.join("native-shards.oldBr5").exists(),
        "dry-run must not delete"
    );

    let mut apply_out = Vec::new();
    let apply_opts = Options {
        apply: true,
        ..dry_opts
    };
    execute(&apply_opts, &mut apply_out).unwrap();
    let apply_text = String::from_utf8(apply_out).unwrap();
    assert!(
        !shards.join("native-shards.oldMn1").exists(),
        "{apply_text}"
    );
    assert!(
        !shards.join("native-shards.oldBr5").exists(),
        "{apply_text}"
    );
    for kept in [
        "native-shards.newMn2",
        "native-shards.citBr3",
        "native-shards.kepBr4",
        "native-shards.newBr6",
        "native-shards.fail07",
        "native-shards.actv08",
    ] {
        assert!(
            shards.join(kept).exists(),
            "{kept} should be kept:\n{apply_text}"
        );
    }
    assert!(root.join("issue-309/baseline-record/keep.txt").exists());
    assert!(root.join("check-passes/abc").exists());
}

#[test]
fn focused_native_branches_protect_unmerged_worktrees_handoffs_keep_and_symlinks() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    let (_main_rev, _branch_rev) = init_repo(&repo);
    // Create a merged local branch and an unmerged local branch with a slash.
    git(&repo, &["branch", "merged-branch", "main"]);
    git(&repo, &["checkout", "--quiet", "-b", "feat/active-slash"]);
    git(
        &repo,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgSign=false",
            "-c",
            "core.hooksPath=/dev/null",
            "commit",
            "--quiet",
            "--allow-empty",
            "-m",
            "unmerged",
        ],
    );
    git(&repo, &["checkout", "--quiet", "main"]);

    let root = repo.join("local/verification");
    let native = root.join("native");
    let handoffs = repo.join("local/handoffs");
    fs::create_dir_all(&native).unwrap();
    fs::create_dir_all(&handoffs).unwrap();

    for dir in [
        "feat-active-slash",
        "merged-branch",
        "gone-branch",
        "gone-cited",
        "gone-kept",
    ] {
        fs::create_dir_all(native.join(dir)).unwrap();
        fs::write(native.join(dir).join("shot.png"), "png").unwrap();
    }
    fs::write(
        handoffs.join("note.md"),
        "see local/verification/native/gone-cited/run-1\n",
    )
    .unwrap();
    fs::write(native.join("gone-kept/.keep"), "").unwrap();

    // Symlink inside native/ must never be deleted or followed into its target.
    let external = tmp.path().join("external-target");
    fs::create_dir_all(&external).unwrap();
    fs::write(external.join("precious.txt"), "keep").unwrap();
    std::os::unix::fs::symlink(&external, native.join("symlinked-branch")).unwrap();

    let mut out = Vec::new();
    let opts = Options {
        apply: true,
        native_shards_only: false,
        root: Some(root.clone()),
        handoffs: Some(handoffs),
        repo,
        active_services: ActiveServices::Known(BTreeSet::new()),
        ..Options::default()
    };
    execute(&opts, &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(native.join("feat-active-slash").exists(), "{text}");
    assert!(native.join("gone-cited").exists(), "{text}");
    assert!(native.join("gone-kept").exists(), "{text}");
    assert!(
        native.join("symlinked-branch").symlink_metadata().is_ok(),
        "{text}"
    );
    assert!(external.join("precious.txt").exists(), "{text}");
    assert!(!native.join("merged-branch").exists(), "{text}");
    assert!(!native.join("gone-branch").exists(), "{text}");
}

#[test]
fn stale_top_dirs_respect_age_active_services_handoffs_keep_and_baselines() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    init_repo(&repo);

    let root = repo.join("local/verification");
    let handoffs = repo.join("local/handoffs");
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(&handoffs).unwrap();

    for dir in [
        "check.old123",
        "check.act456",
        "ci-500.old789",
        "ci-501.cit012",
        "native-diagnosis.old345",
        "native-diagnosis.kep678",
        "issue-508",
        "issue-309",
        "check-passes",
    ] {
        fs::create_dir_all(root.join(dir)).unwrap();
        fs::write(root.join(dir).join("exit"), "0\n").unwrap();
    }
    fs::write(handoffs.join("ci.md"), "logged in ci-501.cit012\n").unwrap();
    fs::write(root.join("native-diagnosis.kep678/.keep"), "").unwrap();

    let mut active = BTreeSet::new();
    active.insert("cuba-check.act456.service".into());

    // First run at current `now`: everything is newer than 7 days -> nothing pruned.
    let mut recent_out = Vec::new();
    let recent_opts = Options {
        apply: true,
        root: Some(root.clone()),
        handoffs: Some(handoffs.clone()),
        repo: repo.clone(),
        active_services: ActiveServices::Known(active.clone()),
        older_than_days: 7,
        now: SystemTime::now(),
        ..Options::default()
    };
    execute(&recent_opts, &mut recent_out).unwrap();
    assert!(root.join("check.old123").exists());
    assert!(root.join("ci-500.old789").exists());
    assert!(root.join("native-diagnosis.old345").exists());

    // Simulate 10 days later: only unprotected stale check/ci/diagnosis dirs are pruned.
    let mut aged_out = Vec::new();
    let aged_opts = Options {
        now: SystemTime::now() + Duration::from_secs(10 * 86_400),
        ..recent_opts
    };
    execute(&aged_opts, &mut aged_out).unwrap();
    let text = String::from_utf8(aged_out).unwrap();
    assert!(!root.join("check.old123").exists(), "{text}");
    assert!(!root.join("ci-500.old789").exists(), "{text}");
    assert!(!root.join("native-diagnosis.old345").exists(), "{text}");
    for kept in [
        "check.act456",
        "ci-501.cit012",
        "native-diagnosis.kep678",
        "issue-508",
        "issue-309",
        "check-passes",
    ] {
        assert!(root.join(kept).exists(), "{kept} must stay:\n{text}");
    }
}

#[test]
fn include_failed_prunes_only_old_unreferenced_failures_and_is_refused_with_shards_only() {
    assert_eq!(
        run(&["--native-shards-only".into(), "--include-failed".into(),]),
        2
    );

    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    let (main_rev, _) = init_repo(&repo);
    let root = repo.join("local/verification");
    let shards = root.join("native-shards");
    let handoffs = repo.join("local/handoffs");
    fs::create_dir_all(&shards).unwrap();
    fs::create_dir_all(&handoffs).unwrap();

    make_shard_run(
        &shards,
        "native-shards.failOld",
        &main_rev,
        "main",
        false,
        4096,
    );
    make_shard_run(
        &shards,
        "native-shards.failCit",
        &main_rev,
        "main",
        false,
        4096,
    );
    fs::write(handoffs.join("debug.md"), "see native-shards.failCit\n").unwrap();
    make_shard_run(
        &shards,
        "native-shards.failKep",
        &main_rev,
        "main",
        false,
        4096,
    );
    fs::write(shards.join("native-shards.failKep/.keep"), "").unwrap();

    let mut out = Vec::new();
    let opts = Options {
        apply: true,
        include_failed: true,
        older_than_days: 7,
        root: Some(root),
        shards_dir: Some(shards.clone()),
        handoffs: Some(handoffs),
        repo,
        active_services: ActiveServices::Known(BTreeSet::new()),
        now: SystemTime::now() + Duration::from_secs(10 * 86_400),
        ..Options::default()
    };
    execute(&opts, &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(!shards.join("native-shards.failOld").exists(), "{text}");
    assert!(shards.join("native-shards.failCit").exists(), "{text}");
    assert!(shards.join("native-shards.failKep").exists(), "{text}");
}

#[test]
fn evid8_warnings_report_passing_shard_and_steady_state_ceilings_excluding_baselines() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    let (main_rev, _) = init_repo(&repo);
    let root = repo.join("local/verification");
    let shards = root.join("native-shards");
    let handoffs = repo.join("local/handoffs");
    fs::create_dir_all(&shards).unwrap();
    fs::create_dir_all(&handoffs).unwrap();

    // Large named baseline under issue-309 should NOT trigger steady-state warning.
    fs::create_dir_all(root.join("issue-309/baseline-record")).unwrap();
    fs::write(
        root.join("issue-309/baseline-record/big.bin"),
        vec![1u8; 65_536],
    )
    .unwrap();

    // Small passing shard run exceeding a tiny test passing-shard ceiling, while steady-state stays below its ceiling.
    make_shard_run(
        &shards,
        "native-shards.pass01",
        &main_rev,
        "main",
        true,
        16_384,
    );

    let mut out = Vec::new();
    let opts = Options {
        apply: false,
        root: Some(root.clone()),
        shards_dir: Some(shards.clone()),
        handoffs: Some(handoffs.clone()),
        repo: repo.clone(),
        active_services: ActiveServices::Known(BTreeSet::new()),
        passing_shard_ceiling: 8_192,
        steady_state_ceiling: 60_000,
        ..Options::default()
    };
    execute(&opts, &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(
        text.contains("EVID-8 warning: passing shard run native-shards.pass01"),
        "{text}"
    );
    assert!(
        !text.contains("EVID-8 warning: steady-state verification size"),
        "baseline bytes must not trigger steady-state warning:\n{text}"
    );

    // Lower steady-state ceiling so steady-state warning fires too.
    let mut out2 = Vec::new();
    let opts2 = Options {
        steady_state_ceiling: 8_192,
        ..opts
    };
    execute(&opts2, &mut out2).unwrap();
    let text2 = String::from_utf8(out2).unwrap();
    assert!(
        text2.contains("EVID-8 warning: steady-state verification size"),
        "{text2}"
    );
}

#[test]
fn nested_keep_markers_protect_focused_runs_and_exclude_nested_baselines() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    init_repo(&repo);
    let root = repo.join("local/verification");
    let native = root.join("native");
    let handoffs = repo.join("local/handoffs");
    fs::create_dir_all(&native).unwrap();
    fs::create_dir_all(&handoffs).unwrap();

    // A merged/gone branch holding a child focused run pinned by `.keep` must survive.
    let nested_run = native.join("gone-branch/abc1234-20261216-120000-XXXXXX");
    fs::create_dir_all(&nested_run).unwrap();
    fs::write(nested_run.join("shot.png"), "png").unwrap();
    fs::write(nested_run.join(".keep"), "").unwrap();

    // A top-level directory whose baseline subdirectory holds `.keep` is excluded from steady-state.
    let nested_baseline = root.join("custom-baseline/record");
    fs::create_dir_all(&nested_baseline).unwrap();
    fs::write(nested_baseline.join("big.bin"), vec![1u8; 65_536]).unwrap();
    fs::write(nested_baseline.join(".keep"), "").unwrap();

    let mut out = Vec::new();
    let opts = Options {
        apply: true,
        root: Some(root.clone()),
        handoffs: Some(handoffs.clone()),
        repo: repo.clone(),
        active_services: ActiveServices::Known(BTreeSet::new()),
        steady_state_ceiling: 32_768,
        ..Options::default()
    };
    execute(&opts, &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(nested_run.join("shot.png").exists(), "{text}");
    assert!(
        !text.contains("EVID-8 warning: steady-state verification size"),
        "nested baseline must be excluded from steady-state:\n{text}"
    );

    // Pinning one child inside `native-shards/` or `native/` must NOT classify the container
    // itself as a named baseline or suppress the steady-state EVID-8 warning.
    let shards = root.join("native-shards");
    let main_rev = git(&repo, &["rev-parse", "main"]);
    make_shard_run(
        &shards,
        "native-shards.pin001",
        &main_rev,
        "main",
        true,
        4096,
    );
    fs::write(shards.join("native-shards.pin001/.keep"), "").unwrap();
    make_shard_run(
        &shards,
        "native-shards.unp002",
        &main_rev,
        "main",
        false,
        65_536,
    );

    let mut out2 = Vec::new();
    let opts2 = Options {
        apply: false,
        root: Some(root),
        shards_dir: Some(shards),
        handoffs: Some(handoffs),
        repo,
        active_services: ActiveServices::Known(BTreeSet::new()),
        steady_state_ceiling: 32_768,
        ..Options::default()
    };
    execute(&opts2, &mut out2).unwrap();
    let text2 = String::from_utf8(out2).unwrap();
    assert!(
        text2.contains("EVID-8 warning: steady-state verification size"),
        "a .keep inside native-shards/ or native/ must not suppress the steady-state warning:\n{text2}"
    );
}

#[test]
fn unavailable_systemd_protects_runs_without_exit_and_symlinks_everywhere_are_skipped() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    let (main_rev, _) = init_repo(&repo);
    let root = repo.join("local/verification");
    let shards = root.join("native-shards");
    let native = root.join("native");
    let handoffs = repo.join("local/handoffs");
    fs::create_dir_all(&shards).unwrap();
    fs::create_dir_all(&native).unwrap();
    fs::create_dir_all(&handoffs).unwrap();

    // Active/in-flight runs lacking `exit` must be protected when systemd is unavailable,
    // even with --include-failed and aged past --older-than-days.
    let inflight_shard = shards.join("native-shards.infl01");
    fs::create_dir_all(&inflight_shard).unwrap();
    fs::write(
        inflight_shard.join("run.log"),
        format!("revision: {main_rev}\n"),
    )
    .unwrap();

    let inflight_check = root.join("check.infl02");
    fs::create_dir_all(&inflight_check).unwrap();
    fs::write(inflight_check.join("run.log"), "running\n").unwrap();

    // Broken symlinks and valid symlinks across native-shards/, native/, and top-level check.*
    let external = tmp.path().join("external");
    fs::create_dir_all(&external).unwrap();
    fs::write(external.join("keep.txt"), "ok").unwrap();
    std::os::unix::fs::symlink(&external, shards.join("native-shards.sym001")).unwrap();
    std::os::unix::fs::symlink(
        tmp.path().join("missing-target"),
        native.join("broken-link"),
    )
    .unwrap();
    std::os::unix::fs::symlink(&external, root.join("check.sym002")).unwrap();

    // native/timing-* and native/detached age-gating
    fs::create_dir_all(native.join("timing-abc123")).unwrap();
    fs::create_dir_all(native.join("detached")).unwrap();

    let mut out = Vec::new();
    let opts = Options {
        apply: true,
        include_failed: true,
        older_than_days: 7,
        root: Some(root.clone()),
        shards_dir: Some(shards.clone()),
        handoffs: Some(handoffs),
        repo,
        active_services: ActiveServices::Unavailable,
        now: SystemTime::now() + Duration::from_secs(10 * 86_400),
        ..Options::default()
    };
    execute(&opts, &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("user systemd unavailable"), "{text}");
    assert!(inflight_shard.exists(), "{text}");
    assert!(inflight_check.exists(), "{text}");
    assert!(
        shards
            .join("native-shards.sym001")
            .symlink_metadata()
            .is_ok(),
        "{text}"
    );
    assert!(
        native.join("broken-link").symlink_metadata().is_ok(),
        "{text}"
    );
    assert!(
        root.join("check.sym002").symlink_metadata().is_ok(),
        "{text}"
    );
    assert!(external.join("keep.txt").exists(), "{text}");
    assert!(!native.join("timing-abc123").exists(), "{text}");
    assert!(!native.join("detached").exists(), "{text}");
}

/// A repository with an empty `local/handoffs/` and `local/verification/native/`, and the
/// options that prune it.
fn focused_fixture(tmp: &Path) -> (PathBuf, PathBuf, Options) {
    let repo = tmp.join("repo");
    fs::create_dir_all(&repo).unwrap();
    init_repo(&repo);
    let root = repo.join("local/verification");
    let handoffs = repo.join("local/handoffs");
    fs::create_dir_all(root.join("native")).unwrap();
    fs::create_dir_all(&handoffs).unwrap();
    let options = Options {
        apply: true,
        root: Some(root.clone()),
        handoffs: Some(handoffs.clone()),
        repo,
        active_services: ActiveServices::Known(BTreeSet::new()),
        ..Options::default()
    };
    (root.join("native"), handoffs, options)
}

fn make_focused_run(native: &Path, branch: &str, run: &str) -> PathBuf {
    let dir = native.join(branch).join(run);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("shot.png"), "png").unwrap();
    dir
}

fn execute_text(options: &Options) -> String {
    let mut out = Vec::new();
    execute(options, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn a_handoff_that_names_a_focused_run_in_any_form_protects_that_run_alone() {
    const CITED: &str = "0a1b2c3d-20261223-140108-qFcjH7";
    const UNCITED: &str = "0a1b2c3d-dirty-20261223-132057-MgtMm1";
    for (form, note) in [
        (
            "long path",
            format!("`local/verification/native/gone/{CITED}`"),
        ),
        (
            "short path",
            format!("evidence `native/gone/{CITED}`, 3 passed"),
        ),
        ("bare name", format!("Captures of `{CITED}` show it")),
        (
            "a file in the run",
            format!("native/gone/{CITED}/bribe-1/one.png"),
        ),
        ("a file named after it", format!("see {CITED}.log")),
        (
            "the end of a sentence",
            format!("It ran in native/gone/{CITED}."),
        ),
        (
            "after an equals sign",
            format!("run=/x/native/gone/{CITED}\n"),
        ),
        (
            "its ending after an ellipsis",
            "then `…-140108-qFcjH7`, the Casino test alone".into(),
        ),
        ("its ending alone", "and `140108-qFcjH7/one.png`".into()),
        (
            "its id after an ellipsis",
            "plus `0a1b2c3d-…-qFcjH7` and".into(),
        ),
        ("its id alone", "runs (`qFcjH7` and `INjtKI`)".into()),
        ("its id in a path", "the fixture (`…/qFcjH7/cash-1`)".into()),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let (native, handoffs, options) = focused_fixture(tmp.path());
        let cited = make_focused_run(&native, "gone", CITED);
        let uncited = make_focused_run(&native, "gone", UNCITED);
        fs::write(handoffs.join("handoff.md"), note).unwrap();
        let text = execute_text(&options);
        assert!(cited.join("shot.png").exists(), "{form}:\n{text}");
        assert!(!uncited.exists(), "{form}:\n{text}");
    }
}

#[test]
fn a_handoff_that_names_no_existing_run_of_a_cited_branch_protects_all_of_them() {
    const FIRST: &str = "0a1b2c3d-20261223-140108-qFcjH7";
    const SECOND: &str = "4e5f6a7b-20261223-140150-IuZAj1";
    for note in [
        "local/verification/native/gone",
        "Runs are under native/gone.",
        "`native/gone/` (newest directories)",
        "native/gone/0a1b2c3d-*",
        "native/gone/<run>/shot.png",
        "native/gone/0a1b2c3d-20261223-140108-deleted",
        "native/gone/0a1b2c3d-20261223-140108-qFcjH7-old",
        "native/gone/0a1b2c3d-20261223-140108-qFcjH7 and native/gone/",
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let (native, handoffs, options) = focused_fixture(tmp.path());
        let runs = [FIRST, SECOND].map(|run| make_focused_run(&native, "gone", run));
        let other = make_focused_run(&native, "gone-too", SECOND);
        fs::write(handoffs.join("handoff.md"), note).unwrap();
        let text = execute_text(&options);
        for run in runs {
            assert!(run.join("shot.png").exists(), "{note}:\n{text}");
        }
        assert!(!other.exists(), "{note}:\n{text}");
    }
}

#[test]
fn a_cited_run_in_a_folder_pruned_by_age_protects_the_whole_folder() {
    const CITED: &str = "0a1b2c3d-20261223-140108-qFcjH7";
    const UNCITED: &str = "4e5f6a7b-20261223-140150-IuZAj1";
    for folder in ["detached", "timing-old"] {
        for (note, kept) in [
            (format!("local/verification/native/{folder}/{CITED}"), true),
            (format!("native/{folder}/{CITED}/shot.png"), true),
            (format!("Captures of `{CITED}`"), true),
            ("`…-140108-qFcjH7`".into(), true),
            (format!("native/{folder}/"), true),
            ("a longer word, qFcjH7x or xqFcjH7".into(), false),
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let (native, handoffs, mut options) = focused_fixture(tmp.path());
            options.older_than_days = 0;
            options.now = SystemTime::now() + Duration::from_secs(172_800);
            let runs = [CITED, UNCITED].map(|run| make_focused_run(&native, folder, run));
            fs::write(handoffs.join("handoff.md"), &note).unwrap();
            let text = execute_text(&options);
            for run in runs {
                assert_eq!(run.exists(), kept, "{folder}, {note}:\n{text}");
            }
        }
    }
}

#[test]
fn a_text_log_with_a_nul_byte_still_cites_a_run_and_an_image_does_not() {
    const RUN: &str = "0a1b2c3d-20261223-140108-qFcjH7";
    for (file, kept) in [("run.log", true), ("notes", true), ("shot.PNG", false)] {
        let tmp = tempfile::tempdir().unwrap();
        let (native, handoffs, options) = focused_fixture(tmp.path());
        let run = make_focused_run(&native, "gone", RUN);
        fs::write(handoffs.join(file), format!("\0 native/gone/{RUN}\n")).unwrap();
        let text = execute_text(&options);
        assert_eq!(run.exists(), kept, "{file}:\n{text}");
    }
}

#[test]
fn a_pinned_focused_run_keeps_itself_and_loose_files_but_not_its_siblings() {
    let tmp = tempfile::tempdir().unwrap();
    let (native, _, options) = focused_fixture(tmp.path());
    let pinned = make_focused_run(&native, "gone", "0a1b2c3d-20261223-140108-qFcjH7");
    let sibling = make_focused_run(&native, "gone", "4e5f6a7b-20261223-140150-IuZAj1");
    fs::write(pinned.join(".keep"), "").unwrap();
    fs::write(native.join("gone/notes.txt"), "loose").unwrap();
    let external = tmp.path().join("external");
    fs::create_dir_all(&external).unwrap();
    fs::write(external.join("precious.txt"), "keep").unwrap();
    std::os::unix::fs::symlink(&external, native.join("gone/link")).unwrap();

    let text = execute_text(&options);
    assert!(pinned.join("shot.png").exists(), "{text}");
    assert!(!sibling.exists(), "{text}");
    assert!(native.join("gone/notes.txt").exists(), "{text}");
    assert!(
        native.join("gone/link").symlink_metadata().is_ok(),
        "{text}"
    );
    assert!(external.join("precious.txt").exists(), "{text}");
}

#[test]
fn branch_option_prunes_only_that_branch_and_still_protects_what_is_cited() {
    const CITED: &str = "0a1b2c3d-20261223-140108-qFcjH7";
    const UNCITED: &str = "4e5f6a7b-20261223-140150-IuZAj1";
    let tmp = tempfile::tempdir().unwrap();
    let (native, handoffs, mut options) = focused_fixture(tmp.path());
    let cited = make_focused_run(&native, "feat-one", CITED);
    let uncited = make_focused_run(&native, "feat-one", UNCITED);
    let other = make_focused_run(&native, "gone", UNCITED);
    let root = native.parent().unwrap().to_owned();
    fs::create_dir_all(root.join("check.old123")).unwrap();
    fs::write(root.join("check.old123/exit"), "0\n").unwrap();
    options.older_than_days = 0;
    options.now = SystemTime::now() + Duration::from_secs(172_800);
    let main_rev = git(&options.repo, &["rev-parse", "main"]);
    for name in ["native-shards.older1", "native-shards.newer2"] {
        make_shard_run(
            &root.join("native-shards"),
            name,
            &main_rev,
            "main",
            true,
            16,
        );
    }
    fs::write(handoffs.join("handoff.md"), CITED).unwrap();

    // The branch's own spelling, slash included, names its directory.
    options.branch = Some("feat/one".into());
    let text = execute_text(&options);
    assert!(text.contains("scope: native/feat-one"), "{text}");
    assert!(cited.exists(), "{text}");
    assert!(!uncited.exists(), "{text}");
    assert!(other.exists(), "{text}");
    assert!(root.join("check.old123").exists(), "{text}");
    assert!(
        root.join("native-shards/native-shards.older1").exists(),
        "{text}"
    );
    assert!(
        root.join("native-shards/native-shards.newer2").exists(),
        "{text}"
    );

    options.branch = Some("no-such-branch".into());
    let error = execute(&options, &mut Vec::new()).unwrap_err();
    assert!(
        error.to_string().contains("native/no-such-branch"),
        "{error}"
    );
}

#[test]
fn branch_option_refuses_the_scopes_it_would_contradict() {
    for other in ["--native-shards-only", "--include-failed"] {
        let args = ["--branch", "issue-1", other].map(String::from);
        let error = parse(&args).err().expect(other).to_string();
        assert!(error.contains("--branch"), "{error}");
    }
    let args = ["--branch", "issue-1"].map(String::from);
    assert_eq!(
        parse(&args).unwrap().unwrap().branch.as_deref(),
        Some("issue-1")
    );
}
