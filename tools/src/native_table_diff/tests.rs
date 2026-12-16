use super::*;
use serde_json::json;
use std::fs;

/// Writes one seat reply, `NNN-response.jsonl`, under `root/dir`.
fn reply(root: &Path, dir: &str, name: &str, settled: bool, popover: Value) {
    let dir = root.join(dir);
    fs::create_dir_all(&dir).unwrap();
    let line = json!({"settled": settled, "table": {"popover": popover, "camera": name}});
    fs::write(
        dir.join(format!("{name}-response.jsonl")),
        format!("{line}\n"),
    )
    .unwrap();
}

fn popover() -> Options {
    Options {
        field: "popover".into(),
        all_replies: false,
    }
}

fn sequences(root: &Path, options: &Options) -> BTreeMap<String, Vec<Vec<Value>>> {
    Run::read(root, options).unwrap().keys
}

#[test]
fn a_test_directory_reads_as_its_key_and_its_settled_values_in_request_order() {
    let run = tempfile::tempdir().unwrap();
    reply(run.path(), "removal-Ab3xYz", "002", true, json!("B"));
    reply(run.path(), "removal-Ab3xYz", "001", true, json!("A"));
    reply(run.path(), "removal-Ab3xYz", "010", true, json!("C"));
    assert_eq!(
        sequences(run.path(), &popover()),
        BTreeMap::from([(
            "removal".to_string(),
            vec![vec![json!("A"), json!("B"), json!("C")]]
        )])
    );
}

#[test]
fn a_sharded_run_pairs_a_test_whatever_its_shard() {
    let single = tempfile::tempdir().unwrap();
    reply(single.path(), "removal-Ab3xYz", "001", true, json!("A"));
    let sharded = tempfile::tempdir().unwrap();
    reply(
        sharded.path(),
        "shard-2/removal-Qq9w0e",
        "001",
        true,
        json!("A"),
    );
    fs::write(sharded.path().join("run.log"), "revision: x\n").unwrap();
    fs::create_dir(sharded.path().join("shard-1")).unwrap();
    assert_eq!(
        sequences(single.path(), &popover()),
        sequences(sharded.path(), &popover())
    );
}

#[test]
fn repeats_collapse_but_a_closed_popover_between_two_openings_stays() {
    let run = tempfile::tempdir().unwrap();
    for (n, value) in [json!("A"), json!("A"), Value::Null, Value::Null, json!("A")]
        .into_iter()
        .enumerate()
    {
        reply(
            run.path(),
            "removal-Ab3xYz",
            &format!("{n:03}"),
            true,
            value,
        );
    }
    assert_eq!(
        sequences(run.path(), &popover())["removal"],
        vec![vec![json!("A"), Value::Null, json!("A")]]
    );
}

#[test]
fn unsettled_replies_are_skipped_unless_all_replies_are_asked_for() {
    let run = tempfile::tempdir().unwrap();
    reply(run.path(), "removal-Ab3xYz", "001", true, json!("A"));
    reply(run.path(), "removal-Ab3xYz", "002", false, json!("moving"));
    reply(run.path(), "removal-Ab3xYz", "003", true, json!("B"));
    assert_eq!(
        sequences(run.path(), &popover())["removal"],
        vec![vec![json!("A"), json!("B")]]
    );
    let all = Options {
        all_replies: true,
        ..popover()
    };
    assert_eq!(
        sequences(run.path(), &all)["removal"],
        vec![vec![json!("A"), json!("moving"), json!("B")]]
    );
}

#[test]
fn a_subdirectory_keeps_its_stable_name_after_the_test_name() {
    let run = tempfile::tempdir().unwrap();
    reply(
        run.path(),
        "donated-terror-Gu3BoN/late-oriente-first",
        "001",
        true,
        json!("A"),
    );
    reply(run.path(), "donated-terror-Gu3BoN", "001", true, json!("B"));
    assert_eq!(
        sequences(run.path(), &popover()),
        BTreeMap::from([
            ("donated-terror".to_string(), vec![vec![json!("B")]]),
            (
                "donated-terror/late-oriente-first".to_string(),
                vec![vec![json!("A")]]
            ),
        ])
    );
}

#[test]
fn directories_sharing_a_key_read_as_a_set_whatever_order_they_were_made_in() {
    let first = tempfile::tempdir().unwrap();
    reply(
        first.path(),
        "withdraw-construct-aaaaaa",
        "001",
        true,
        json!("Z"),
    );
    reply(
        first.path(),
        "withdraw-construct-bbbbbb",
        "001",
        true,
        json!("A"),
    );
    let second = tempfile::tempdir().unwrap();
    reply(
        second.path(),
        "withdraw-construct-aaaaaa",
        "001",
        true,
        json!("A"),
    );
    reply(
        second.path(),
        "withdraw-construct-bbbbbb",
        "001",
        true,
        json!("Z"),
    );
    assert_eq!(
        sequences(first.path(), &popover()),
        sequences(second.path(), &popover())
    );
}

fn arguments(a: &Path, b: &Path, extra: &[&str]) -> Vec<String> {
    let mut args = vec![a.display().to_string(), b.display().to_string()];
    args.extend(extra.iter().map(|s| s.to_string()));
    args
}

/// Runs the command on two runs; returns its status and standard output.
fn command(a: &Path, b: &Path, extra: &[&str]) -> (u8, String) {
    let mut out = vec![];
    let status = compare(&arguments(a, b, extra), &mut out).unwrap_or_else(|e| panic!("{e:#}"));
    (status, String::from_utf8(out).unwrap())
}

fn error(a: &Path, b: &Path, extra: &[&str]) -> String {
    format!(
        "{:#}",
        compare(&arguments(a, b, extra), &mut vec![]).expect_err("an error")
    )
}

/// Two runs under one directory, so that a default list beside RUN_B is cleaned up.
fn two_runs() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = (dir.path().join("a"), dir.path().join("b"));
    (dir, a, b)
}

#[test]
fn runs_whose_values_match_exit_0_though_a_step_settled_in_more_requests() {
    let (_dir, a, b) = two_runs();
    reply(&a, "removal-Ab3xYz", "001", true, json!("A"));
    reply(&a, "removal-Ab3xYz", "002", true, json!("B"));
    reply(&b, "removal-Qq9w0e", "001", true, json!("A"));
    reply(&b, "removal-Qq9w0e", "002", false, json!("A"));
    reply(&b, "removal-Qq9w0e", "003", true, json!("A"));
    reply(&b, "removal-Qq9w0e", "004", true, json!("B"));
    let (status, out) = command(&a, &b, &["--field", "popover"]);
    assert_eq!(status, 0, "{out}");
    assert!(out.contains("1 keys compared, 0 differ"), "{out}");
    assert!(b.with_extension("table-diff.txt").is_file(), "{out}");
}

#[test]
fn a_differing_value_exits_1_and_names_the_test_and_both_values() {
    let (_dir, a, b) = two_runs();
    reply(&a, "removal-Ab3xYz", "001", true, json!({"title": "Rally"}));
    reply(
        &a,
        "removal-Ab3xYz",
        "002",
        true,
        json!({"title": "Terror"}),
    );
    reply(&b, "removal-Qq9w0e", "001", true, json!({"title": "Rally"}));
    reply(&b, "removal-Qq9w0e", "002", true, json!({"title": "March"}));
    reply(&a, "same-aaaaaa", "001", true, json!("X"));
    reply(&b, "same-bbbbbb", "001", true, json!("X"));
    let (status, out) = command(&a, &b, &["--field", "popover"]);
    assert_eq!(status, 1, "{out}");
    assert!(out.contains("2 keys compared, 1 differ"), "{out}");
    assert!(
        out.contains(r#"removal: value 2 at title: "Terror" → "March""#),
        "{out}"
    );
    assert!(!out.contains("same:"), "{out}");
}

#[test]
fn a_test_found_in_one_run_only_exits_1_and_is_named() {
    let (_dir, a, b) = two_runs();
    reply(&a, "removal-Ab3xYz", "001", true, json!("A"));
    reply(&b, "removal-Qq9w0e", "001", true, json!("A"));
    reply(&b, "rally-Qq9w0e", "001", true, json!("A"));
    let (status, out) = command(&a, &b, &["--field", "popover"]);
    assert_eq!(status, 1, "{out}");
    assert!(out.contains("only in candidate: 1"), "{out}");
    assert!(out.contains("rally"), "{out}");
}

#[test]
fn an_ambiguous_key_is_reported_and_differs_only_when_its_sets_differ() {
    let (_dir, a, b) = two_runs();
    for (run, values) in [(&a, ["Z", "A"]), (&b, ["A", "Z"])] {
        reply(run, "art-aaaaaa", "001", true, json!(values[0]));
        reply(run, "art-bbbbbb", "001", true, json!(values[1]));
    }
    let (status, out) = command(&a, &b, &["--field", "popover"]);
    assert_eq!(status, 0, "{out}");
    assert!(
        out.contains("ambiguous keys (directories compared in any order): 1"),
        "{out}"
    );
    assert!(out.contains("art (2 and 2 directories)"), "{out}");

    reply(&b, "art-cccccc", "001", true, json!("Q"));
    let (status, out) = command(&a, &b, &["--field", "popover"]);
    assert_eq!(status, 1, "{out}");
    assert!(out.contains("art (2 and 3 directories)"), "{out}");
}

#[test]
fn a_call_without_a_field_is_refused_before_either_run_is_read() {
    // Neither run exists, so reading one would fail with its path instead (#578).
    let (dir, a, b) = two_runs();
    let list = dir.path().join("list.txt");
    let list = list.display().to_string();
    for extra in [
        &[][..],
        &["--all-replies"],
        &["--list", &list],
        &["--all-replies", "--list", &list],
    ] {
        let message = error(&a, &b, extra);
        assert!(message.contains("a field is required"), "{message}");
        assert!(message.contains("--field NAME"), "{message}");
        assert_eq!(run(&arguments(&a, &b, extra)), 2, "{extra:?} exits 2");
    }
    assert!(!dir.path().join("list.txt").exists());
    assert!(!dir.path().join("b.table-diff.txt").exists());
}

#[test]
fn a_reply_without_the_field_or_table_or_settled_flag_is_an_error() {
    let (_dir, a, b) = two_runs();
    reply(&b, "removal-Qq9w0e", "001", true, json!("A"));
    let dir = a.join("removal-Ab3xYz");
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("001-response.jsonl");
    for (line, expected) in [
        (
            json!({"settled": true, "table": {}}).to_string(),
            "no table.popover",
        ),
        // A reply that would be skipped is still checked.
        (
            json!({"settled": false, "table": {}}).to_string(),
            "no table.popover",
        ),
        (json!({"settled": false}).to_string(), "no table"),
        (
            json!({"table": {"popover": null}}).to_string(),
            "no settled flag",
        ),
        (r#"{"settled": true, "table""#.to_string(), "EOF"),
    ] {
        fs::write(&file, format!("{line}\n")).unwrap();
        let message = error(&a, &b, &["--field", "popover"]);
        assert!(message.contains(expected), "{message}");
        assert!(message.contains("001-response.jsonl"), "{message}");
    }
}

#[test]
fn a_list_inside_either_run_is_refused() {
    let (_dir, a, b) = two_runs();
    reply(&a, "removal-Ab3xYz", "001", true, json!("A"));
    reply(&b, "removal-Qq9w0e", "001", true, json!("A"));
    let inside = a.join("list.txt");
    let message = error(
        &a,
        &b,
        &[
            "--field",
            "popover",
            "--list",
            &inside.display().to_string(),
        ],
    );
    assert!(message.contains("inside a run"), "{message}");
    assert!(!inside.exists());

    let alias = b.join("removal-Qq9w0e/../list.txt");
    let message = error(
        &a,
        &b,
        &["--field", "popover", "--list", &alias.display().to_string()],
    );
    assert!(message.contains("inside a run"), "{message}");
    assert!(!b.join("list.txt").exists());

    // A directory link outside both runs that leads into one.
    let into = a.parent().unwrap().join("into-b");
    std::os::unix::fs::symlink(&b, &into).unwrap();
    let message = error(
        &a,
        &b,
        &[
            "--field",
            "popover",
            "--list",
            &into.join("list.txt").display().to_string(),
        ],
    );
    assert!(message.contains("inside a run"), "{message}");
    assert!(!b.join("list.txt").exists());
}

#[test]
fn a_key_with_several_directories_in_one_run_only_is_reported_as_ambiguous() {
    let (_dir, a, b) = two_runs();
    reply(&a, "removal-Ab3xYz", "001", true, json!("A"));
    reply(&b, "removal-Qq9w0e", "001", true, json!("A"));
    reply(&a, "art-aaaaaa", "001", true, json!("A"));
    reply(&a, "art-bbbbbb", "001", true, json!("B"));
    let (status, out) = command(&a, &b, &["--field", "popover"]);
    assert_eq!(status, 1, "{out}");
    assert!(out.contains("art (2 and 0 directories)"), "{out}");
    assert!(out.contains("only in base: 1"), "{out}");
}

#[test]
fn a_repeated_sequence_counts_once_for_each_directory() {
    let (_dir, a, b) = two_runs();
    reply(&a, "art-aaaaaa", "001", true, json!("A"));
    reply(&a, "art-bbbbbb", "001", true, json!("A"));
    reply(&b, "art-aaaaaa", "001", true, json!("A"));
    let (status, out) = command(&a, &b, &["--field", "popover"]);
    assert_eq!(status, 1, "{out}");
    assert!(
        out.contains(r#"art: directory 2 of 2 and 1, value 1: "A" → (absent)"#),
        "{out}"
    );
}

#[test]
fn a_run_with_no_seat_replies_is_an_error() {
    let (_dir, a, b) = two_runs();
    reply(&a, "removal-Ab3xYz", "001", true, json!("A"));
    fs::create_dir_all(b.join("cash-wads-Zu6rCY")).unwrap();
    fs::write(b.join("cash-wads-Zu6rCY/arrival.png"), "").unwrap();
    let message = error(&a, &b, &["--field", "popover"]);
    assert!(message.contains("no seat replies in this run"), "{message}");
}

#[test]
fn the_command_exits_2_on_a_missing_run_or_bad_arguments() {
    let (_dir, a, b) = two_runs();
    fs::create_dir_all(&b).unwrap();
    let missing = |args: &[String]| run(args);
    assert_eq!(missing(&arguments(&a, &b, &["--field", "popover"])), 2);
    assert_eq!(missing(&[b.display().to_string()]), 2);
    assert_eq!(
        missing(&[
            b.display().to_string(),
            b.display().to_string(),
            "--colour".into()
        ]),
        2
    );
}

#[test]
fn a_difference_deep_in_a_long_value_is_shown_at_its_path() {
    let (_dir, a, b) = two_runs();
    let long = "x".repeat(400);
    reply(
        &a,
        "removal-Ab3xYz",
        "001",
        true,
        json!({"bounds": long, "rows": [{"head": "Rally"}]}),
    );
    reply(
        &b,
        "removal-Qq9w0e",
        "001",
        true,
        json!({"bounds": long, "rows": [{"head": "Terror"}]}),
    );
    reply(&b, "removal-Qq9w0e", "002", true, json!("extra"));
    let (status, out) = command(&a, &b, &["--field", "popover"]);
    assert_eq!(status, 1, "{out}");
    assert!(
        out.contains(r#"removal: value 1 at rows[0].head: "Rally" → "Terror""#),
        "{out}"
    );
}

#[test]
fn a_directory_one_run_lacks_is_named_by_its_position_in_the_set() {
    let (_dir, a, b) = two_runs();
    reply(&a, "art-aaaaaa", "001", true, json!("A"));
    reply(&b, "art-aaaaaa", "001", true, json!("A"));
    reply(&b, "art-bbbbbb", "001", true, json!("B"));
    let (status, out) = command(&a, &b, &["--field", "popover"]);
    assert_eq!(status, 1, "{out}");
    assert!(
        out.contains(r#"art: directory 2 of 1 and 2, value 1: (absent) → "B""#),
        "{out}"
    );
}

#[test]
fn a_list_that_is_a_link_is_refused_wherever_it_leads() {
    let (dir, a, b) = two_runs();
    reply(&a, "removal-Ab3xYz", "001", true, json!("A"));
    reply(&b, "removal-Qq9w0e", "001", true, json!("A"));
    let inside = b.join("new.txt");
    let outside = dir.path().join("outside.txt");
    let (first, second) = (dir.path().join("first.txt"), dir.path().join("second.txt"));
    std::os::unix::fs::symlink(&inside, &second).unwrap();
    std::os::unix::fs::symlink("second.txt", &first).unwrap();
    let to_outside = dir.path().join("to-outside.txt");
    std::os::unix::fs::symlink(&outside, &to_outside).unwrap();
    // A link into a run, a chain of two links into a run, and a link to a file outside both.
    for link in [&second, &first, &to_outside] {
        let message = error(
            &a,
            &b,
            &["--field", "popover", "--list", &link.display().to_string()],
        );
        assert!(
            message.contains("is a link; name the file itself"),
            "{message}"
        );
    }
    assert!(!inside.exists());
    assert!(!outside.exists());
}

#[test]
fn an_array_that_grows_is_shown_at_its_first_differing_element() {
    let (_dir, a, b) = two_runs();
    let rows = |n: usize| -> Vec<Value> {
        (0..n)
            .map(|i| json!({"head": format!("row {i} {}", "x".repeat(200))}))
            .collect()
    };
    let mut grown = rows(3);
    grown.push(json!({"head": "Terror"}));
    reply(&a, "removal-Ab3xYz", "001", true, json!({"rows": rows(3)}));
    reply(&b, "removal-Qq9w0e", "001", true, json!({"rows": grown}));
    let mut changed = rows(3);
    changed[1] = json!({"head": "Rally"});
    reply(
        &a,
        "rally-Ab3xYz",
        "001",
        true,
        json!([rows(3)[0], rows(3)[1]]),
    );
    reply(
        &b,
        "rally-Qq9w0e",
        "001",
        true,
        json!([rows(3)[0], changed[1], rows(3)[2]]),
    );
    let (status, out) = command(&a, &b, &["--field", "popover"]);
    assert_eq!(status, 1, "{out}");
    assert!(
        out.contains(r#"removal: value 1 at rows[3]: (absent) → {"head":"Terror"}"#),
        "{out}"
    );
    assert!(
        out.contains(r#"rally: value 1 at [1].head: "row 1 "#),
        "{out}"
    );
    assert!(out.contains(r#"→ "Rally""#), "{out}");
}

/// Packs all test directories inside `dir` (excluding `run.log`, `exit`, `timing-*`, and `*.png`)
/// into `dir/evidence.tar.zst` and removes the packed directories, matching `scripts/native-shards`.
fn compact_dir(dir: &Path) {
    let entries: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| {
            name != "run.log"
                && name != "exit"
                && name != "evidence.tar.zst"
                && !name.starts_with("timing-")
        })
        .collect();
    assert!(
        !entries.is_empty(),
        "nothing to compact in {}",
        dir.display()
    );
    let archive = dir.join("evidence.tar.zst");
    let mut tar = std::process::Command::new("tar")
        .arg("-cf")
        .arg("-")
        .arg("-C")
        .arg(dir)
        .arg("--exclude=*.png")
        .arg("--")
        .args(&entries)
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let tar_out = tar.stdout.take().unwrap();
    let zstd = std::process::Command::new("zstd")
        .args(["-q", "-o"])
        .arg(&archive)
        .stdin(std::process::Stdio::from(tar_out))
        .status()
        .unwrap();
    let tar_status = tar.wait().unwrap();
    assert!(tar_status.success(), "tar failed");
    assert!(zstd.success(), "zstd failed");
    for name in entries {
        let path = dir.join(name);
        if path.is_dir() {
            fs::remove_dir_all(&path).unwrap();
        } else {
            fs::remove_file(&path).unwrap();
        }
    }
}

#[test]
fn a_compacted_sharded_run_matches_its_unpacked_run_identically() {
    let (_dir, a, b) = two_runs();
    for run in [&a, &b] {
        fs::create_dir_all(run.join("shard-1/timing-abc123")).unwrap();
        fs::write(
            run.join("shard-1/timing-abc123/summary.txt"),
            "result: passed\n",
        )
        .unwrap();
        fs::write(run.join("shard-1/run.log"), "ok\n").unwrap();
        fs::write(run.join("shard-1/exit"), "0\n").unwrap();
        reply(run, "shard-1/removal-Ab3xYz", "002", true, json!("B"));
        reply(run, "shard-1/removal-Ab3xYz", "001", true, json!("A"));
        reply(run, "shard-1/removal-Ab3xYz", "003", false, json!("moving"));
        reply(
            run,
            "shard-1/donated-terror-Gu3BoN/late-oriente-first",
            "001",
            true,
            json!("C"),
        );
        fs::create_dir_all(run.join("shard-1/capture-only-Zu6rCY")).unwrap();
        fs::write(run.join("shard-1/capture-only-Zu6rCY/shot.png"), "png").unwrap();

        fs::create_dir_all(run.join("shard-2")).unwrap();
        reply(
            run,
            "shard-2/rally-Qq9w0e",
            "001",
            true,
            json!({"title": "Rally"}),
        );
    }
    compact_dir(&b.join("shard-1"));
    compact_dir(&b.join("shard-2"));
    assert!(b.join("shard-1/evidence.tar.zst").is_file());
    assert!(!b.join("shard-1/removal-Ab3xYz").exists());

    let (status, out) = command(&a, &b, &["--field", "popover"]);
    assert_eq!(status, 0, "{out}");
    assert!(out.contains("3 keys compared, 0 differ"), "{out}");
    // Identical directory, reply, unsettled, and capture-only counts on both sides.
    let base_line = out.lines().find(|l| l.starts_with("base: ")).unwrap();
    let cand_line = out.lines().find(|l| l.starts_with("candidate: ")).unwrap();
    fn stats(line: &str) -> &str {
        line.split_once(": ").unwrap().1.split_once(": ").unwrap().1
    }
    assert_eq!(stats(base_line), stats(cand_line), "{out}");
}

#[test]
fn two_compacted_runs_report_differing_values_and_single_run_archive_works() {
    let (_dir, a, b) = two_runs();
    reply(&a, "rally-Ab3xYz", "001", true, json!({"title": "Rally"}));
    reply(&b, "rally-Qq9w0e", "001", true, json!({"title": "March"}));
    compact_dir(&a);
    compact_dir(&b);
    let (status, out) = command(&a, &b, &["--field", "popover"]);
    assert_eq!(status, 1, "{out}");
    assert!(
        out.contains(r#"rally: value 1 at title: "Rally" → "March""#),
        "{out}"
    );
}

#[test]
fn long_paths_inside_compacted_archive_are_read_without_truncation() {
    let (_dir, a, b) = two_runs();
    let long_test = format!("{}-Ab3xYz", "very_long_native_regression_name".repeat(3));
    let long_sub = format!("{}/{}", "nested_subdir_segment".repeat(2), "leaf_step");
    let rel = format!("{long_test}/{long_sub}");
    assert!(rel.len() > 130);
    reply(&a, &rel, "001", true, json!("ok"));
    reply(&b, &rel, "001", true, json!("ok"));
    compact_dir(&b);
    let (status, out) = command(&a, &b, &["--field", "popover"]);
    assert_eq!(status, 0, "{out}");
    assert!(out.contains("1 keys compared, 0 differ"), "{out}");
}

#[test]
fn malformed_reply_or_corrupt_archive_or_symlink_archive_exits_2() {
    let (_dir, a, b) = two_runs();
    reply(&a, "removal-Ab3xYz", "001", true, json!("A"));
    // Corrupt zstd bytes
    fs::create_dir_all(&b).unwrap();
    fs::write(b.join("evidence.tar.zst"), b"not-zstd-at-all").unwrap();
    let msg = error(&a, &b, &["--field", "popover"]);
    assert!(msg.contains("evidence.tar.zst"), "{msg}");
    assert_eq!(run(&arguments(&a, &b, &["--field", "popover"])), 2);

    // Symlink evidence.tar.zst refused
    fs::remove_file(b.join("evidence.tar.zst")).unwrap();
    let outside = b.parent().unwrap().join("outside.tar.zst");
    fs::write(&outside, b"anything").unwrap();
    std::os::unix::fs::symlink(&outside, b.join("evidence.tar.zst")).unwrap();
    let msg = error(&a, &b, &["--field", "popover"]);
    assert!(msg.contains("archive is a link"), "{msg}");
    fs::remove_file(b.join("evidence.tar.zst")).unwrap();

    // Missing table.<field> inside a valid archive
    let bad = b.join("removal-Qq9w0e");
    fs::create_dir_all(&bad).unwrap();
    fs::write(
        bad.join("001-response.jsonl"),
        format!("{}\n", json!({"settled": true, "table": {}})),
    )
    .unwrap();
    compact_dir(&b);
    let msg = error(&a, &b, &["--field", "popover"]);
    assert!(msg.contains("no table.popover"), "{msg}");
    assert!(msg.contains("001-response.jsonl"), "{msg}");
}

/// Builds a minimal raw 512-byte ustar tar archive with one entry and compresses it with zstd.
fn write_raw_tar_zst(dest: &Path, name: &str, typeflag: u8, payload: &[u8]) {
    let mut header = [0u8; 512];
    header[..name.len()].copy_from_slice(name.as_bytes());
    header[100..108].copy_from_slice(b"0000644\0");
    header[108..116].copy_from_slice(b"0000000\0");
    header[116..124].copy_from_slice(b"0000000\0");
    let size = format!("{:011o}\0", payload.len());
    header[124..136].copy_from_slice(size.as_bytes());
    header[136..148].copy_from_slice(b"00000000000\0");
    header[148..156].copy_from_slice(b"        ");
    header[156] = typeflag;
    header[257..263].copy_from_slice(b"ustar\0");
    header[263..265].copy_from_slice(b"00");
    let sum: u32 = header.iter().map(|&b| u32::from(b)).sum();
    let chk = format!("{sum:06o}\0 ");
    header[148..156].copy_from_slice(chk.as_bytes());

    let mut tar_bytes = Vec::new();
    tar_bytes.extend_from_slice(&header);
    tar_bytes.extend_from_slice(payload);
    let pad = (512 - (payload.len() % 512)) % 512;
    tar_bytes.extend(std::iter::repeat_n(0u8, pad));
    tar_bytes.extend(std::iter::repeat_n(0u8, 1024));

    let mut zstd = std::process::Command::new("zstd")
        .args(["-q", "-o"])
        .arg(dest)
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    zstd.stdin.take().unwrap().write_all(&tar_bytes).unwrap();
    assert!(zstd.wait().unwrap().success());
}

#[test]
fn unsafe_paths_and_links_inside_archive_are_refused() {
    let (_dir, a, b) = two_runs();
    reply(&a, "removal-Ab3xYz", "001", true, json!("A"));
    fs::create_dir_all(&b).unwrap();
    let archive = b.join("evidence.tar.zst");

    for (name, typeflag, expected) in [
        ("../escape/001-response.jsonl", b'0', "parent traversal"),
        ("/etc/001-response.jsonl", b'0', "absolute archive path"),
        ("removal-Ab3xYz/link", b'2', "refusing link entry"),
    ] {
        let _ = fs::remove_file(&archive);
        write_raw_tar_zst(&archive, name, typeflag, b"");
        let msg = error(&a, &b, &["--field", "popover"]);
        assert!(msg.contains(expected), "{name}: {msg}");
    }
}

/// Appends one tar entry (with configurable magic and ustar prefix) to `buf`.
fn push_tar_entry(
    buf: &mut Vec<u8>,
    name: &str,
    prefix: &str,
    magic: &[u8; 6],
    typeflag: u8,
    payload: &[u8],
) {
    let mut header = [0u8; 512];
    header[..name.len()].copy_from_slice(name.as_bytes());
    header[100..108].copy_from_slice(b"0000644\0");
    header[108..116].copy_from_slice(b"0000000\0");
    header[116..124].copy_from_slice(b"0000000\0");
    let size = format!("{:011o}\0", payload.len());
    header[124..136].copy_from_slice(size.as_bytes());
    header[136..148].copy_from_slice(b"00000000000\0");
    header[148..156].copy_from_slice(b"        ");
    header[156] = typeflag;
    header[257..263].copy_from_slice(magic);
    if magic == b"ustar\0" {
        header[263..265].copy_from_slice(b"00");
    }
    header[345..345 + prefix.len()].copy_from_slice(prefix.as_bytes());
    let sum: u32 = header.iter().map(|&b| u32::from(b)).sum();
    let chk = format!("{sum:06o}\0 ");
    header[148..156].copy_from_slice(chk.as_bytes());
    buf.extend_from_slice(&header);
    buf.extend_from_slice(payload);
    let pad = (512 - (payload.len() % 512)) % 512;
    buf.extend(std::iter::repeat_n(0u8, pad));
}

fn write_tar_bytes_zst(dest: &Path, tar_bytes: &[u8]) {
    let mut zstd = std::process::Command::new("zstd")
        .args(["-q", "-o"])
        .arg(dest)
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    zstd.stdin.take().unwrap().write_all(tar_bytes).unwrap();
    assert!(zstd.wait().unwrap().success());
}

#[test]
fn ustar_prefix_pax_header_and_non_ustar_header_are_parsed_correctly() {
    let (_dir, a, b) = two_runs();
    let payload = format!("{}\n", json!({"settled": true, "table": {"popover": "ok"}}));

    // 1. ustar prefix with ustar\0 magic
    reply(&a, "ustar-test-Ab3xYz/nested", "001", true, json!("ok"));
    // 2. non-ustar GNU header with garbage in bytes 345..500 (must ignore prefix!)
    reply(&a, "gnu-old-Ab3xYz", "001", true, json!("ok"));
    // 3. PAX extended header setting path and size
    reply(&a, "pax-test-Ab3xYz/deep/sub", "001", true, json!("ok"));

    fs::create_dir_all(&b).unwrap();
    let mut tar = Vec::new();
    push_tar_entry(
        &mut tar,
        "001-response.jsonl",
        "ustar-test-Qq9w0e/nested",
        b"ustar\0",
        b'0',
        payload.as_bytes(),
    );
    push_tar_entry(
        &mut tar,
        "gnu-old-Qq9w0e/001-response.jsonl",
        "ignored-gnu-atime-garbage",
        b"ustar ",
        b'0',
        payload.as_bytes(),
    );
    let pax_path = "pax-test-Qq9w0e/deep/sub/001-response.jsonl";
    let pax_rec = format!("path={pax_path}\n");
    let pax_len = pax_rec.len() + 1 + (pax_rec.len() + 3).to_string().len();
    let pax_payload = format!("{pax_len} {pax_rec}");
    assert_eq!(pax_payload.len(), pax_len);
    push_tar_entry(
        &mut tar,
        "PaxHeader",
        "",
        b"ustar\0",
        b'x',
        pax_payload.as_bytes(),
    );
    push_tar_entry(
        &mut tar,
        "placeholder",
        "",
        b"ustar\0",
        b'0',
        payload.as_bytes(),
    );
    tar.extend(std::iter::repeat_n(0u8, 1024));
    write_tar_bytes_zst(&b.join("evidence.tar.zst"), &tar);

    let (status, out) = command(&a, &b, &["--field", "popover"]);
    assert_eq!(status, 0, "{out}");
    assert!(out.contains("3 keys compared, 0 differ"), "{out}");
}

#[test]
fn non_utf8_long_name_and_truncated_tar_streams_exit_2() {
    let (_dir, a, b) = two_runs();
    reply(&a, "removal-Ab3xYz", "001", true, json!("A"));
    fs::create_dir_all(&b).unwrap();
    let archive = b.join("evidence.tar.zst");

    // Non-UTF-8 GNU long name
    let mut tar = Vec::new();
    push_tar_entry(
        &mut tar,
        "././@LongLink",
        "",
        b"ustar ",
        b'L',
        &[0xff, 0xfe, 0],
    );
    push_tar_entry(&mut tar, "ignored", "", b"ustar ", b'0', b"");
    tar.extend(std::iter::repeat_n(0u8, 1024));
    write_tar_bytes_zst(&archive, &tar);
    let msg = error(&a, &b, &["--field", "popover"]);
    assert!(msg.contains("non-UTF-8 GNU long name"), "{msg}");

    // Truncated tar header (< 512 bytes)
    let _ = fs::remove_file(&archive);
    write_tar_bytes_zst(&archive, &[b'x'; 200]);
    let msg = error(&a, &b, &["--field", "popover"]);
    assert!(msg.contains("truncated tar header"), "{msg}");

    // Truncated tar entry payload
    let _ = fs::remove_file(&archive);
    let mut trunc = Vec::new();
    push_tar_entry(
        &mut trunc,
        "removal-Qq9w0e/001-response.jsonl",
        "",
        b"ustar\0",
        b'0',
        &vec![b'a'; 2048],
    );
    trunc.truncate(600);
    write_tar_bytes_zst(&archive, &trunc);
    let msg = error(&a, &b, &["--field", "popover"]);
    assert!(msg.contains("truncated tar entry"), "{msg}");
}

#[test]
fn early_error_in_large_archive_is_not_masked_by_zstd_sigpipe() {
    let (_dir, a, b) = two_runs();
    reply(&a, "removal-Ab3xYz", "001", true, json!("A"));
    fs::create_dir_all(&b).unwrap();
    let archive = b.join("evidence.tar.zst");

    // Put a malformed reply first, followed by >256 KiB of payload so closing stdout triggers SIGPIPE in zstd.
    let mut tar = Vec::new();
    let bad = format!("{}\n", json!({"settled": true, "table": {}}));
    push_tar_entry(
        &mut tar,
        "removal-Qq9w0e/001-response.jsonl",
        "",
        b"ustar\0",
        b'0',
        bad.as_bytes(),
    );
    let filler = vec![b'Z'; 512 * 1024];
    push_tar_entry(
        &mut tar,
        "other-Qq9w0e/blob.bin",
        "",
        b"ustar\0",
        b'0',
        &filler,
    );
    tar.extend(std::iter::repeat_n(0u8, 1024));
    write_tar_bytes_zst(&archive, &tar);

    let msg = error(&a, &b, &["--field", "popover"]);
    assert!(
        msg.contains("no table.popover") && msg.contains("001-response.jsonl"),
        "early parse diagnostic was masked: {msg}"
    );
}
