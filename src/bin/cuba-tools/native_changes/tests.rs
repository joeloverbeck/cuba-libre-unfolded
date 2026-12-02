use super::*;

#[derive(Default)]
struct Memory {
    current: HashMap<String, String>,
    base: HashMap<String, String>,
}

impl Memory {
    fn both(mut self, path: &str, text: &str) -> Self {
        self.current.insert(path.into(), text.into());
        self.base.insert(path.into(), text.into());
        self
    }
    fn now(mut self, path: &str, text: &str) -> Self {
        self.current.insert(path.into(), text.into());
        self
    }
    fn was(mut self, path: &str, text: &str) -> Self {
        self.base.insert(path.into(), text.into());
        self
    }
    fn gone(mut self, path: &str) -> Self {
        self.current.remove(path);
        self
    }
}

impl Sources for Memory {
    fn current(&self, path: &str) -> Result<Option<String>> {
        Ok(self.current.get(path).cloned())
    }
    fn base(&self, path: &str) -> Result<Option<String>> {
        Ok(self.base.get(path).cloned())
    }
    fn present(&self, path: &str) -> Result<bool> {
        Ok(self.current.contains_key(path))
    }
}

const HARNESS: &str = r#"
    #[path = "native/rally.rs"]
    mod rally;
    #[cfg(feature = "review")]
    #[path = "native/review.rs"]
    mod review;
    pub struct Native;
    impl Native {
        pub fn settle(&self) -> u8 { 1 }
    }
    fn launch() -> Native { Native }
    fn launch_quiet() -> Native { Native }
    #[test]
    #[ignore = "needs Vulkan"]
    fn regression_root() { let app = launch(); app.settle(); }
"#;
const RALLY: &str = r#"
    use super::*;
    use super::launch as start;
    fn pay(n: u8) -> u8 { n }
    #[test]
    #[ignore = "needs Vulkan"]
    fn regression_pays() { let app = launch(); pay(app.settle()); }
    #[test]
    #[ignore = "needs Vulkan"]
    fn regression_waits() { let app = launch(); }
    #[test]
    #[ignore = "needs Vulkan"]
    fn regression_starts() { start(); }
"#;
const REVIEW: &str = r#"
    #[test]
    #[ignore = "needs Vulkan"]
    fn regression_reviews() { super::launch(); }
"#;
const LIB: &str = "pub mod table;\npub mod rules;";
const TABLE: &str = r#"
    pub fn draw() -> u8 { 2 }
    #[cfg(test)]
    mod tests {
        fn ask() -> u8 { 3 }
        mod twelve;
    }
"#;
const TWELVE: &str = r#"
    #[test]
    #[ignore = "needs Vulkan"]
    fn regression_twelve() { super::ask(); }
"#;

fn sources() -> Memory {
    Memory::default()
        .both("tests/native/review.rs", REVIEW)
        .both("src/lib.rs", LIB)
        .both("src/table/tests/twelve.rs", TWELVE)
}

/// Sources with the harness, rally and library as given, the rest unchanged.
fn with(harness: (&str, &str), rally: (&str, &str), table: (&str, &str)) -> Memory {
    sources()
        .now(APP_ROOT, harness.1)
        .was(APP_ROOT, harness.0)
        .now("tests/native/rally.rs", rally.1)
        .was("tests/native/rally.rs", rally.0)
        .now("src/table.rs", table.1)
        .was("src/table.rs", table.0)
}

fn app() -> Vec<String> {
    [
        "regression_root",
        "rally::regression_pays",
        "rally::regression_waits",
        "rally::regression_starts",
    ]
    .map(String::from)
    .to_vec()
}

fn library() -> Vec<String> {
    vec!["table::tests::twelve::regression_twelve".to_string()]
}

fn run(sources: &Memory, changed: &[&str]) -> Report {
    let changed: Vec<String> = changed.iter().map(|s| s.to_string()).collect();
    analyse(sources, &changed, &app(), &library()).unwrap()
}

fn selected(report: &Report) -> Vec<(String, &str)> {
    report
        .run
        .iter()
        .map(|s| (s.target.to_string(), s.name.as_str()))
        .collect()
}

fn names_of(report: &Report) -> Vec<&str> {
    report.run.iter().map(|s| s.name.as_str()).collect()
}

fn same(text: &str) -> (&str, &str) {
    (text, text)
}

#[test]
fn a_changed_body_lists_only_its_regression() {
    let changed = RALLY.replace("pay(app.settle()); }", "pay(app.settle()); pay(2); }");
    let s = with(same(HARNESS), (RALLY, &changed), same(TABLE));
    let report = run(&s, &["tests/native/rally.rs"]);
    assert_eq!(
        selected(&report),
        [("app".to_string(), "rally::regression_pays")]
    );
    assert_eq!(report.run[0].reason, "body changed");
    assert!(report.uncertain.is_empty() && report.other.is_empty() && report.harness.is_empty());
}

#[test]
fn a_comment_or_layout_change_lists_nothing() {
    let changed = RALLY.replace(
        "fn pay(n: u8) -> u8 { n }",
        "// pays\nfn pay(n: u8)\n  -> u8 {\n n\n}",
    );
    let s = with(same(HARNESS), (RALLY, &changed), same(TABLE));
    let report = run(&s, &["tests/native/rally.rs"]);
    assert!(report.run.is_empty() && report.uncertain.is_empty());
}

#[test]
fn a_changed_helper_lists_its_callers_through_other_helpers() {
    let changed = HARNESS.replace("{ 1 }", "{ 4 }");
    let s = with((HARNESS, &changed), same(RALLY), same(TABLE));
    let report = run(&s, &[APP_ROOT]);
    assert_eq!(
        names_of(&report),
        ["regression_root", "rally::regression_pays"]
    );
    assert!(
        report.run[0]
            .reason
            .starts_with("names `settle` in `impl Native`"),
        "{}",
        report.run[0].reason
    );
    assert_eq!(report.harness, [APP_ROOT]);
    // The gated module's regression does not name `settle`.
    assert!(report.unlisted.is_empty());
}

#[test]
fn a_helper_used_as_a_value_lists_its_regression() {
    let rally = RALLY.replace(
        "fn regression_waits() { let app = launch(); }",
        "fn regression_waits() { let f = pay; f(1); }",
    );
    let changed = rally.replace("{ n }", "{ n + 1 }");
    let s = with(same(HARNESS), (&rally, &changed), same(TABLE));
    let report = run(&s, &["tests/native/rally.rs"]);
    assert_eq!(
        names_of(&report),
        ["rally::regression_pays", "rally::regression_waits"]
    );
}

#[test]
fn a_gated_regression_is_reported_as_unlisted() {
    let changed = HARNESS.replace(
        "fn launch() -> Native { Native }",
        "fn launch() -> Native { let n = Native; n }",
    );
    let s = with((HARNESS, &changed), same(RALLY), same(TABLE));
    let report = run(&s, &[APP_ROOT]);
    assert_eq!(report.run.len(), 4, "{:?}", report.run);
    assert_eq!(report.unlisted.len(), 1);
    assert_eq!(report.unlisted[0].name, "review::regression_reviews");
}

#[test]
fn a_changed_import_lists_the_regressions_that_name_it() {
    let changed = RALLY.replace(
        "use super::launch as start;",
        "use super::launch_quiet as start;",
    );
    let s = with(same(HARNESS), (RALLY, &changed), same(TABLE));
    let report = run(&s, &["tests/native/rally.rs"]);
    assert_eq!(names_of(&report), ["rally::regression_starts"]);
    assert!(report.run[0].reason.starts_with("names import `start`"));
    assert!(report.uncertain.is_empty(), "{:?}", report.uncertain);
}

#[test]
fn a_removed_item_a_regression_still_names_lists_it() {
    // Rally's own `launch` shadows the harness's through the glob import; removing it changes
    // what `regression_waits` calls without changing its body.
    let rally = RALLY.replace("fn pay(", "fn launch() -> Native { Native }\nfn pay(");
    let s = with(same(HARNESS), (&rally, RALLY), same(TABLE));
    let report = run(&s, &["tests/native/rally.rs"]);
    assert_eq!(
        names_of(&report),
        [
            "rally::regression_pays",
            "rally::regression_waits",
            // Its import names `launch` too, though it imports the harness's: name matching
            // can add regressions.
            "rally::regression_starts"
        ]
    );
    assert!(report.run[1].reason.contains("removed `launch`"));
}

#[test]
fn changed_declarations_and_glob_imports_are_reported() {
    let harness = HARNESS.replace("native/rally.rs", "native/rally_moved.rs");
    let rally = RALLY.replace("use super::*;", "use super::rally_support::*;");
    let s = sources()
        .now(APP_ROOT, &harness)
        .was(APP_ROOT, HARNESS)
        .now("tests/native/rally_moved.rs", &rally)
        .was("tests/native/rally_moved.rs", RALLY)
        .both("src/table.rs", TABLE);
    let report = run(&s, &[APP_ROOT, "tests/native/rally_moved.rs"]);
    let uncertain = report.uncertain.join("\n");
    assert!(
        uncertain.contains("the declaration of module `rally` changed"),
        "{uncertain}"
    );
    assert!(
        uncertain.contains("changed outside its named items"),
        "{uncertain}"
    );
}

#[test]
fn a_new_regression_is_listed_and_a_deleted_one_is_not() {
    let changed = RALLY.replace(
        "fn regression_waits() { let app = launch(); }",
        "fn regression_new() {}",
    );
    let s = with(same(HARNESS), (RALLY, &changed), same(TABLE));
    let listing = [
        "regression_root",
        "rally::regression_pays",
        "rally::regression_new",
        "rally::regression_starts",
    ]
    .map(String::from);
    let report = analyse(&s, &["tests/native/rally.rs".into()], &listing, &library()).unwrap();
    assert_eq!(names_of(&report), ["rally::regression_new"]);
    assert_eq!(report.run[0].reason, "new");
}

#[test]
fn a_library_regression_is_listed_with_its_full_path() {
    let changed = TWELVE.replace("super::ask();", "super::ask(); super::ask();");
    let s =
        with(same(HARNESS), same(RALLY), same(TABLE)).now("src/table/tests/twelve.rs", &changed);
    let report = run(&s, &["src/table/tests/twelve.rs"]);
    assert_eq!(
        selected(&report),
        [(
            "library".to_string(),
            "table::tests::twelve::regression_twelve"
        )]
    );
    assert!(report.other.is_empty());
}

#[test]
fn a_library_harness_change_lists_its_callers_and_game_code_is_only_reported() {
    let harness_changed = TABLE.replace("{ 3 }", "{ 5 }");
    let s = with(same(HARNESS), same(RALLY), (TABLE, &harness_changed));
    let report = run(&s, &["src/table.rs"]);
    assert_eq!(
        names_of(&report),
        ["table::tests::twelve::regression_twelve"]
    );
    assert_eq!(report.harness, ["src/table.rs"]);
    assert!(report.other.is_empty());

    let game_changed = TABLE.replace("{ 2 }", "{ 6 }");
    let s = with(same(HARNESS), same(RALLY), (TABLE, &game_changed)).now("art/layout.json", "{}");
    let report = run(&s, &["src/table.rs", "art/layout.json"]);
    assert!(report.run.is_empty());
    assert_eq!(report.other, ["art/layout.json", "src/table.rs"]);
}

#[test]
fn a_changed_trait_item_is_always_reported() {
    let base = format!("{HARNESS}\nimpl Drop for Native {{ fn drop(&mut self) {{}} }}");
    let changed = base.replace("fn drop(&mut self) {}", "fn drop(&mut self) { let _ = 1; }");
    let s = with((&base, &changed), same(RALLY), same(TABLE));
    let report = run(&s, &[APP_ROOT]);
    assert!(report.run.is_empty());
    assert_eq!(report.uncertain.len(), 1);
    assert!(
        report.uncertain[0].contains("`drop` in `impl Drop for Native`"),
        "{:?}",
        report.uncertain
    );
}

#[test]
fn a_removed_trait_item_is_reported_with_its_own_file() {
    let rally =
        format!("{RALLY}\nstruct Guard;\nimpl Drop for Guard {{ fn drop(&mut self) {{}} }}");
    let changed = format!("{RALLY}\nstruct Guard;");
    let s = with(same(HARNESS), (&rally, &changed), same(TABLE));
    let report = run(&s, &["tests/native/rally.rs"]);
    assert!(report.run.is_empty(), "{:?}", report.run);
    assert_eq!(report.uncertain.len(), 1, "{:?}", report.uncertain);
    assert!(
        report.uncertain[0].starts_with(
            "removed `drop` in `impl Drop for Guard` (tests/native/rally.rs): the compiler could"
        ),
        "{:?}",
        report.uncertain
    );
    // Rally is not the harness.
    assert!(report.harness.is_empty());

    let base = format!("{HARNESS}\nimpl Drop for Native {{ fn drop(&mut self) {{}} }}");
    let s = with((&base, HARNESS), same(RALLY), same(TABLE));
    let report = run(&s, &[APP_ROOT]);
    assert_eq!(report.harness, [APP_ROOT]);
}

#[test]
fn a_removed_module_declaration_is_reported() {
    let harness = HARNESS.replace(
        "#[cfg(feature = \"review\")]\n    #[path = \"native/review.rs\"]\n    mod review;\n",
        "",
    );
    assert_ne!(harness, HARNESS);
    let s = with((HARNESS, &harness), same(RALLY), same(TABLE));
    let report = run(&s, &[APP_ROOT]);
    let uncertain = report.uncertain.join("\n");
    assert!(
        uncertain.contains("the declaration of module `review` was removed"),
        "{uncertain}"
    );
}

#[test]
fn a_module_file_moved_under_the_same_declaration_reports_the_deleted_file() {
    // `mod twelve;` is unchanged, but its file moves to `twelve/mod.rs` and loses a `Drop`.
    let flat = "src/table/tests/twelve.rs";
    let nested = "src/table/tests/twelve/mod.rs";
    let before =
        format!("{TWELVE}\nstruct Guard;\nimpl Drop for Guard {{ fn drop(&mut self) {{}} }}");
    let after = format!("{TWELVE}\nstruct Guard;");
    let s = with(same(HARNESS), same(RALLY), same(TABLE))
        .gone(flat)
        .was(flat, &before)
        .now(nested, &after);
    let report = run(&s, &[flat, nested]);
    let deleted: Vec<&String> = report
        .uncertain
        .iter()
        .filter(|line| line.contains("deleted"))
        .collect();
    assert_eq!(deleted.len(), 1, "{:?}", report.uncertain);
    assert!(
        deleted[0].starts_with("src/table/tests/twelve.rs was deleted"),
        "{}",
        deleted[0]
    );
    assert_eq!(report.other, [flat]);
    assert_eq!(
        names_of(&report),
        ["table::tests::twelve::regression_twelve"]
    );
}

#[test]
fn a_self_import_is_matched_by_its_module_name() {
    let rally = RALLY.replace("use super::launch as start;", "use super::support::{self};");
    let rally = rally.replace(
        "fn regression_starts() { start(); }",
        "fn regression_starts() { support::go(); }",
    );
    let changed = rally.replace("super::support::{self}", "super::other::support::{self}");
    let s = with(same(HARNESS), (&rally, &changed), same(TABLE));
    let report = run(&s, &["tests/native/rally.rs"]);
    assert_eq!(names_of(&report), ["rally::regression_starts"]);
}

#[test]
fn a_private_helper_reaches_only_its_own_module() {
    // `pay` in rally is private; a same-named private helper in review does not reach it.
    let review = REVIEW.replace(
        "super::launch(); }",
        "super::launch(); pay(); }\nfn pay() {}",
    );
    let changed = RALLY.replace("{ n }", "{ n + 1 }");
    let s =
        with(same(HARNESS), (RALLY, &changed), same(TABLE)).both("tests/native/review.rs", &review);
    let report = run(&s, &["tests/native/rally.rs"]);
    assert_eq!(names_of(&report), ["rally::regression_pays"]);
    assert!(report.unlisted.is_empty());
}

#[test]
fn a_listed_name_the_sources_lack_is_reported() {
    let s = with(same(HARNESS), same(RALLY), same(TABLE));
    let mut listing = app();
    listing.push("rally::regression_generated".into());
    let report = analyse(&s, &[], &listing, &library()).unwrap();
    assert!(report.run.is_empty());
    assert_eq!(report.uncertain.len(), 1);
    assert!(report.uncertain[0].contains("rally::regression_generated"));
}

#[test]
fn the_rendering_names_each_section() {
    let report = Report {
        run: vec![Selected {
            target: Target::Library,
            name: "a::b".into(),
            reason: "new".into(),
        }],
        other: vec!["src/game.rs".into()],
        ..Report::default()
    };
    let text = render(&report, "abc");
    assert!(text.starts_with(
        "changed since abc: 1 native regression to run alone\n  library  a::b  (new)\n"
    ));
    assert!(text.contains("wider focused selectors"));
    assert_eq!(names(&report), "library\ta::b\n");
}

/// Runs `git` in `root` without the user's configuration, hooks or signing.
fn git(root: &Path, args: &[&str]) {
    let status = std::process::Command::new("git")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .arg("-C")
        .arg(root)
        .args([
            "-c",
            "user.name=Checks",
            "-c",
            "user.email=checks@example.invalid",
        ])
        .args([
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "commit.gpgSign=false",
        ])
        .args(args)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?} failed");
}

#[test]
fn real_git_sources_report_deleted_paths_without_reading_any_path() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let file = |path: &str, bytes: &[u8]| std::fs::write(root.join(path), bytes).unwrap();
    // A PNG signature: not UTF-8, as a changed image or font is not.
    let png: &[u8] = b"\x89PNG\r\n\x1a\n\xff\xfe";
    std::fs::create_dir_all(root.join("tests")).unwrap();
    std::fs::create_dir_all(root.join("art")).unwrap();
    file(
        APP_ROOT,
        b"#[test]\n#[ignore = \"needs Vulkan\"]\nfn regression_root() {}\n",
    );
    file("art/changed.png", png);
    file("art/deleted.png", png);
    file("art/untracked.txt", b"kept on disk");
    file("art/data", b"a file before");
    std::fs::create_dir(root.join("art/nested")).unwrap();
    file("art/nested/old.txt", b"inside a directory before");
    symlink("missing-a", root.join("art/link")).unwrap();
    git(root, &["init", "-q"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "base"]);

    file("art/changed.png", &[png, b"\x80"].concat());
    std::fs::remove_file(root.join("art/deleted.png")).unwrap();
    git(root, &["rm", "-q", "--cached", "art/untracked.txt"]);
    std::fs::remove_file(root.join("art/link")).unwrap();
    symlink("missing-b", root.join("art/link")).unwrap();
    std::fs::remove_file(root.join("art/data")).unwrap();
    std::fs::create_dir(root.join("art/data")).unwrap();
    file("art/data/inner.txt", b"a directory now");
    // Its parent directory is a file now.
    std::fs::remove_dir_all(root.join("art/nested")).unwrap();
    file("art/nested", b"a file now");

    let changed: Vec<String> = [
        "art/changed.png",
        "art/data",
        "art/deleted.png",
        "art/link",
        "art/nested/old.txt",
        "art/untracked.txt",
    ]
    .map(String::from)
    .to_vec();
    let git_sources = Git {
        root,
        revision: "HEAD",
    };
    let report = analyse(&git_sources, &changed, &["regression_root".into()], &[]).unwrap();
    let deleted: Vec<&str> = report
        .uncertain
        .iter()
        .filter_map(|line| line.split_once(" was deleted").map(|(path, _)| path))
        .collect();
    assert_eq!(
        deleted,
        ["art/data", "art/deleted.png", "art/nested/old.txt"],
        "{:?}",
        report.uncertain
    );
    assert_eq!(report.uncertain.len(), 3, "{:?}", report.uncertain);
    assert_eq!(report.other, changed);
    assert!(report.run.is_empty());
}

// The native-changing verdict (#384). Expected verdicts follow the definition in
// docs/agents/native-tests.md ("Tickets and deliveries"), not the tool's output.

/// The library's `table` module with its game code and test module as given, the harness and
/// rally unchanged.
fn table_change(before: &str, after: &str) -> Memory {
    with((HARNESS, HARNESS), (RALLY, RALLY), (before, after))
}

#[test]
fn a_change_inside_a_cfg_test_module_is_not_native_changing() {
    let after = TABLE.replace("fn ask() -> u8 { 3 }", "fn ask() -> u8 { 4 }");
    let report = run(&table_change(TABLE, &after), &["src/table.rs"]);
    assert_eq!(report.verdict.kind(), Kind::NotNativeChanging);
    assert!(
        report.verdict.native.is_empty(),
        "{:?}",
        report.verdict.native
    );
}

#[test]
fn a_predicate_moved_out_of_a_test_module_into_game_code_is_native_changing() {
    // #370's shape: a helper leaves the test module and becomes game code.
    let after = TABLE
        .replace("fn ask() -> u8 { 3 }", "use super::ask;")
        .replace(
            "pub fn draw()",
            "pub fn ask() -> u8 { 3 }\n    pub fn draw()",
        );
    let report = run(&table_change(TABLE, &after), &["src/table.rs"]);
    assert_eq!(report.verdict.kind(), Kind::NativeChanging);
    assert_eq!(
        report.verdict.native,
        ["new `ask` in module `table` (src/table.rs)"]
    );
}
