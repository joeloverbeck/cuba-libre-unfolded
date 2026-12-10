use super::*;
use std::io::Cursor;

fn dump(lines: &[&str]) -> Dump {
    Dump::read(Cursor::new(lines.join("\n"))).unwrap()
}

fn compared(base: &[&str], candidate: &[&str]) -> Comparison {
    Comparison::new(&dump(base), &dump(candidate))
}

fn listed(comparison: &Comparison) -> String {
    let mut list = vec![];
    comparison
        .write_list(&mut list, Path::new("base"), Path::new("cand"))
        .unwrap();
    String::from_utf8(list).unwrap()
}

#[test]
fn pairs_records_by_key_whatever_their_order_and_resolves_shared_records() {
    let base = [
        r#"{"key":"a","label":"first","record":{"x":1,"y":[1,2]}}"#,
        r#"{"key":"b","record":{"x":2}}"#,
        r#"{"key":"c","same_as":"a"}"#,
    ];
    let candidate = [
        r#"{"key":"c","record":{"y":[1,2],"x":1}}"#,
        "",
        r#"{"key":"b","record":{"x":2}}"#,
        r#"{"key":"a","label":"renamed","same_as":"c"}"#,
    ];
    let comparison = compared(&base, &candidate);
    assert_eq!(comparison.status(), 0);
    assert_eq!((comparison.paired, comparison.differing), (3, 0));
    let summary = comparison.summary(Path::new("list"));
    assert!(summary.starts_with(
        "surface-diff: 3 base keys, 3 candidate keys; 3 paired, 0 differ; 0 only in base, 0 only in candidate\n"
    ));
    assert!(!summary.contains("paths"), "{summary}");
}

#[test]
fn counts_and_names_the_keys_found_on_one_side_only() {
    let base = [
        r#"{"key":"a","record":1}"#,
        r#"{"key":"gone","label":"the gone state","record":1}"#,
    ];
    let candidate = [
        r#"{"key":"a","record":1}"#,
        r#"{"key":"new1","record":2}"#,
        r#"{"key":"new2","record":2}"#,
    ];
    let comparison = compared(&base, &candidate);
    assert_eq!(comparison.status(), 1);
    let summary = comparison.summary(Path::new("list"));
    assert!(
        summary.contains("1 only in base, 2 only in candidate"),
        "{summary}"
    );
    assert!(
        summary.contains("only in base: 1\n  the gone state [gone]\n"),
        "{summary}"
    );
    assert!(summary.contains("only in candidate: 2\n  new1 [new1]\n  new2 [new2]\n"));
    let list = listed(&comparison);
    assert!(
        list.contains("== only in candidate (2)\nnew1\tnew1\nnew2\tnew2\n"),
        "{list}"
    );
}

#[test]
fn groups_changes_by_path_with_indices_as_stars_and_counts_records() {
    let base = [
        r#"{"key":"a","label":"A","record":{"choices":{"pass":{"explanation":"old","notes":["n1","n2"]}},"panel":"p"}}"#,
        r#"{"key":"b","label":"B","same_as":"a"}"#,
        r#"{"key":"c","label":"C","record":{"choices":{"pass":{"explanation":"old","notes":["n1","n9"]}},"panel":"p"}}"#,
    ];
    let candidate = [
        r#"{"key":"a","record":{"choices":{"pass":{"explanation":"new","notes":["n1","n3"]}},"panel":"p"}}"#,
        r#"{"key":"b","same_as":"a"}"#,
        r#"{"key":"c","record":{"choices":{"pass":{"explanation":"old","notes":["n1","n9"],"rule":"R 1"}},"panel":"p"}}"#,
    ];
    let comparison = compared(&base, &candidate);
    assert_eq!(comparison.status(), 1);
    assert_eq!(comparison.differing, 3);
    let paths: Vec<(&str, usize)> = comparison
        .paths
        .iter()
        .map(|(p, g)| (p.as_str(), g.records))
        .collect();
    assert_eq!(
        paths,
        [
            ("choices.pass.explanation", 2),
            ("choices.pass.notes[*]", 2),
            ("choices.pass.rule", 1),
        ]
    );
    let fields: Vec<(&str, usize)> = comparison
        .fields
        .iter()
        .map(|(f, n)| (f.as_str(), *n))
        .collect();
    assert_eq!(
        fields,
        [
            ("choices … explanation", 2),
            ("choices … notes", 2),
            ("choices … rule", 1)
        ]
    );
    let summary = comparison.summary(Path::new("list"));
    assert!(
        summary.contains("A · choices.pass.notes[1]: \"n2\" → \"n3\"\n"),
        "{summary}"
    );
    assert!(summary.contains("C · choices.pass.rule: (absent) → \"R 1\"\n"));
    let list = listed(&comparison);
    assert!(
        list.contains("       2  choices.pass.explanation: \"old\" → \"new\"  [first: A]\n"),
        "{list}"
    );
}

#[test]
fn quotes_member_names_that_are_not_plain_and_lists_unequal_arrays_whole() {
    let comparison = compared(
        &[r#"{"key":"k","record":{"tags":{"terror:havana":{"rows":[1,2]}}}}"#],
        &[r#"{"key":"k","record":{"tags":{"terror:havana":{"rows":[1,2,3]}}}}"#],
    );
    let paths: Vec<&String> = comparison.paths.keys().collect();
    assert_eq!(paths, [r#"tags["terror:havana"].rows"#]);
    assert_eq!(
        comparison.fields.keys().collect::<Vec<_>>(),
        ["tags … rows"]
    );
    let summary = comparison.summary(Path::new("list"));
    assert!(summary.contains(r#"k · tags["terror:havana"].rows: [1,2] → [1,2,3]"#));
}

#[test]
fn prints_three_examples_per_path_and_a_bounded_number_of_paths_and_characters() {
    let long = "x".repeat(10 * PRINTED_CHARS);
    let mut base = vec![];
    let mut candidate = vec![];
    for i in 0..10 {
        base.push(format!(r#"{{"key":"k{i}","record":{{"text":"old {i}"}}}}"#));
        candidate.push(format!(
            r#"{{"key":"k{i}","record":{{"text":"new {i} {long}"}}}}"#
        ));
    }
    for i in 0..PRINTED + 5 {
        base.push(format!(r#"{{"key":"p{i}","record":{{"f{i}":0}}}}"#));
        candidate.push(format!(r#"{{"key":"p{i}","record":{{"f{i}":1}}}}"#));
    }
    fn as_str(lines: &[String]) -> Vec<&str> {
        lines.iter().map(String::as_str).collect()
    }
    let comparison = compared(&as_str(&base), &as_str(&candidate));
    let summary = comparison.summary(Path::new("list"));
    let examples = summary.lines().filter(|l| l.contains(" · text: ")).count();
    assert_eq!(examples, EXAMPLES, "{summary}");
    assert!(summary.contains("      10  text\n"), "{summary}");
    assert!(
        summary.contains("  … 6 more paths in the list\n"),
        "{summary}"
    );
    assert!(
        summary.contains("  … 6 more fields in the list\n"),
        "{summary}"
    );
    assert!(
        summary
            .lines()
            .all(|l| l.chars().count() < 3 * PRINTED_CHARS),
        "{summary}"
    );
    // The list keeps every distinct change.
    let list = listed(&comparison);
    assert_eq!(list.lines().filter(|l| l.contains("  text: ")).count(), 10);
    assert!(list.contains("  f44: 0 → 1  [first: p44]"), "{list}");
}

#[test]
fn examples_show_different_changes_where_records_repeat_one() {
    // Three records differ elsewhere, so each is its own pair, but change `rule` alike.
    let base = [
        r#"{"key":"a","record":{"rule":"R 1","n":1}}"#,
        r#"{"key":"b","record":{"rule":"R 1","n":2}}"#,
        r#"{"key":"c","record":{"rule":"R 2","n":3}}"#,
    ];
    let candidate = [
        r#"{"key":"a","record":{"rule":"R 9","n":10}}"#,
        r#"{"key":"b","record":{"rule":"R 9","n":20}}"#,
        r#"{"key":"c","record":{"rule":"R 8","n":30}}"#,
    ];
    let comparison = compared(&base, &candidate);
    let rule = &comparison.paths["rule"];
    assert_eq!(rule.records, 3);
    let examples: Vec<&str> = rule.examples.iter().map(|e| e.label.as_str()).collect();
    assert_eq!(examples, ["a", "c"]);
    assert_eq!(comparison.paths["n"].examples.len(), EXAMPLES);
}

#[test]
fn refuses_malformed_lines_repeated_keys_and_unknown_references() {
    for (line, error) in [
        ("{", "line 2"),
        (r#"{"record":1}"#, "no string \"key\""),
        (r#"{"key":"a","record":2}"#, "repeats"),
        (r#"{"key":"b","same_as":"z"}"#, "no earlier line"),
        (r#"{"key":"b","record":1,"same_as":"a"}"#, "exactly one"),
        (r#"{"key":"b"}"#, "exactly one"),
        (r#"{"key":"b","record":1,"extra":0}"#, "unknown member"),
        (r#"[1]"#, "not a JSON object"),
    ] {
        let input = format!("{{\"key\":\"a\",\"record\":1}}\n{line}\n");
        let found = Dump::read(Cursor::new(input))
            .err()
            .map(|e| format!("{e:#}"));
        assert!(
            found.as_deref().is_some_and(|e| e.contains(error)),
            "{line}: {found:?}"
        );
    }
}

#[test]
fn exits_0_without_differences_1_with_them_and_2_on_errors() {
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name).to_string_lossy().into_owned();
    let write = |name: &str, text: &str| std::fs::write(dir.path().join(name), text).unwrap();
    write("base", "{\"key\":\"a\",\"record\":{\"x\":1}}\n");
    write("same", "{\"key\":\"a\",\"record\":{\"x\":1}}\n");
    write("changed", "{\"key\":\"a\",\"record\":{\"x\":2}}\n");
    write("broken", "{\"key\":\n");

    assert_eq!(run(&[path("base"), path("same")]), 0);
    let list = std::fs::read_to_string(path("same.diff.txt")).unwrap();
    assert!(list.contains("paired: 1, differing: 0"), "{list}");

    let chosen = path("chosen.txt");
    assert_eq!(
        run(&[
            path("base"),
            path("changed"),
            "--list".into(),
            chosen.clone()
        ]),
        1
    );
    let list = std::fs::read_to_string(&chosen).unwrap();
    assert!(list.contains("       1  x: 1 → 2  [first: a]"), "{list}");

    assert_eq!(run(&[path("base"), path("broken")]), 2);
    assert_eq!(run(&[path("base"), path("missing")]), 2);
    assert_eq!(run(&[path("base")]), 2);
    assert_eq!(
        run(&[path("base"), path("same"), "--list".into(), path("base")]),
        2
    );
    assert_eq!(
        std::fs::read_to_string(path("base")).unwrap(),
        "{\"key\":\"a\",\"record\":{\"x\":1}}\n"
    );
}

#[test]
fn printed_lines_stay_bounded_however_long_keys_labels_and_paths_are() {
    let long = |c: &str| c.repeat(10 * PRINTED_CHARS);
    let (key, label, member) = (long("k"), long("l"), long("m"));
    let base = [
        format!(r#"{{"key":"{key}","label":"{label}","record":{{"{member}":0}}}}"#),
        format!(r#"{{"key":"{key}-gone","label":"{label}","record":1}}"#),
    ];
    let candidate = [
        format!(r#"{{"key":"{key}","label":"{label}","record":{{"{member}":1}}}}"#),
        format!(r#"{{"key":"{key}-new","label":"{label}","record":1}}"#),
    ];
    let (base, candidate) = (
        base.each_ref().map(String::as_str),
        candidate.each_ref().map(String::as_str),
    );
    let comparison = compared(&base, &candidate);
    let summary = comparison.summary(Path::new("list"));
    // An example line holds a label, a path and two values, each cut to PRINTED_CHARS and a
    // mark, with separators and an indent.
    let bound = 4 * (PRINTED_CHARS + 1) + 20;
    for line in summary.lines() {
        assert!(
            line.chars().count() <= bound,
            "{} chars",
            line.chars().count()
        );
    }
    assert!(summary.contains("only in base: 1"), "{summary}");
    // The list keeps them whole.
    assert!(listed(&comparison).contains(&format!("{key}-gone\t{label}")));
}

#[test]
fn refuses_a_list_that_names_a_dump_by_another_path() {
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name).to_string_lossy().into_owned();
    let dump = "{\"key\":\"a\",\"record\":{\"x\":1}}\n";
    std::fs::write(path("base"), dump).unwrap();
    std::fs::write(path("cand"), dump).unwrap();
    std::fs::create_dir(path("sub")).unwrap();
    std::os::unix::fs::symlink(path("cand"), path("link")).unwrap();
    for list in [path("sub/../base"), path("sub/../cand"), path("link")] {
        assert_eq!(
            run(&[path("base"), path("cand"), "--list".into(), list.clone()]),
            2,
            "{list}"
        );
    }
    for name in ["base", "cand"] {
        assert_eq!(std::fs::read_to_string(path(name)).unwrap(), dump, "{name}");
    }
    // A list that is a new file beside the dumps is written.
    assert_eq!(
        run(&[
            path("base"),
            path("cand"),
            "--list".into(),
            path("sub/../list")
        ]),
        0
    );
    assert!(dir.path().join("list").exists());
}
