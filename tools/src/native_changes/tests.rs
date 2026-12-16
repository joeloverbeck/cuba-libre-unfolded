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
    fn differs(&self, path: &str) -> Result<bool> {
        Ok(self.current.get(path) != self.base.get(path))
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
    analyse(sources, &changed, &app(), &library(), &[]).unwrap()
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

#[test]
fn choice_literals_add_unchanged_regressions_in_listing_order() {
    let s = Memory::default()
        .both(
            APP_ROOT,
            r##"
            #[test] #[ignore] fn handoff() { click(r#"option:directorio:terror"#); }
            #[test] #[ignore] fn successor() { choose("7:directorio:terror"); }
            #[test] #[ignore] fn plain() { choose("directorio:terror"); }
            #[test] #[ignore] fn other() { click("option:directorio:terror:finish"); }
            #[test] #[ignore = "directorio:terror"] fn attribute_only() {}
            "##,
        )
        .both(
            LIBRARY_ROOT,
            r#"
            #[cfg(test)] mod tests {
                #[test] #[ignore] fn inspection() { click("step:directorio:assassinate"); }
            }
            "#,
        );
    let report = analyse(
        &s,
        &[],
        &[
            "successor".into(),
            "other".into(),
            "handoff".into(),
            "attribute_only".into(),
            "plain".into(),
        ],
        &["tests::inspection".into()],
        &["directorio:terror".into(), "directorio:assassinate".into()],
    )
    .unwrap();
    assert_eq!(
        names_of(&report),
        ["successor", "handoff", "plain", "tests::inspection"]
    );
    assert_eq!(report.run[1].reason, "quotes choice `directorio:terror`");
    assert_eq!(
        report.run[3].reason,
        "quotes choice `directorio:assassinate`"
    );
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
    let report = analyse(
        &s,
        &["tests/native/rally.rs".into()],
        &listing,
        &library(),
        &[],
    )
    .unwrap();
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
    let report = analyse(&s, &[], &listing, &library(), &[]).unwrap();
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
fn real_git_sources_distinguish_an_added_path_from_an_invalid_base() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let tracked = "fn tracked() {}\n";
    std::fs::write(root.join("tracked.rs"), tracked).unwrap();
    git(root, &["init", "-q"]);
    git(root, &["add", "tracked.rs"]);
    git(root, &["commit", "-q", "-m", "base"]);
    std::fs::write(root.join("added.rs"), "fn added() {}\n").unwrap();

    let sources = Git {
        root,
        revision: "HEAD",
    };
    assert_eq!(
        sources.base("tracked.rs").unwrap().as_deref(),
        Some(tracked)
    );
    assert_eq!(sources.base("added.rs").unwrap(), None);
    assert!(!sources.differs("tracked.rs").unwrap());
    assert!(sources.differs("added.rs").unwrap());

    let invalid = Git {
        root,
        revision: "missing-base",
    };
    assert!(invalid.base("added.rs").is_err());
    assert!(invalid.differs("added.rs").is_err());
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
    let report = analyse(
        &git_sources,
        &changed,
        &["regression_root".into()],
        &[],
        &[],
    )
    .unwrap();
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

const APP_BINARY: &str = r#"
    mod view;
    const LAYOUT: &str = include_str!("../../art/atlas/main.layout.json");
    fn main() {}
"#;
const VIEW: &str = "pub fn show() -> u8 { 5 }";
const TOOLS: &str = "#[path = \"cuba-tools/native_changes.rs\"]\nmod native_changes;\n\
                     fn seat() -> u32 { 180 }\nfn main() {}";
const INTEGRATION: &str = "mod flow;";

/// Every crate tree the verdict knows, unchanged.
fn crates() -> Memory {
    table_change(TABLE, TABLE)
        .both("src/bin/cuba-libre.rs", APP_BINARY)
        .both("src/bin/view.rs", VIEW)
        .both("src/bin/cuba-tools.rs", TOOLS)
        .both("src/bin/cuba-tools/native_changes.rs", "pub fn report() {}")
        .both("tests/integration/main.rs", INTEGRATION)
        .both("tests/integration/flow.rs", "#[test]\nfn flows() {}")
        .both("art/atlas/main.layout.json", "{}")
        .both("art/atlas/Lato.ttf", "font")
        .both("art/atlas/unused.png", "png")
        .both("Cargo.toml", "[package]")
        .both("scripts/native", "#!/bin/bash")
}

fn verdict(sources: &Memory, changed: &[&str]) -> (Kind, Vec<String>, Vec<String>) {
    let report = run(sources, changed);
    (
        report.verdict.kind(),
        report.verdict.native,
        report.verdict.unclassified,
    )
}

#[test]
fn a_harness_change_is_native_changing() {
    let after = RALLY.replace("fn pay(n: u8) -> u8 { n }", "fn pay(n: u8) -> u8 { n + 1 }");
    let sources = crates().now("tests/native/rally.rs", &after);
    let (kind, native, _) = verdict(&sources, &["tests/native/rally.rs"]);
    assert_eq!(kind, Kind::NativeChanging);
    assert_eq!(
        native,
        ["tests/native/rally.rs: part of the native harness (tests/native.rs and its modules)"]
    );
}

#[test]
fn a_changed_game_item_in_an_app_binary_module_is_native_changing() {
    let sources = crates().now("src/bin/view.rs", "pub fn show() -> u8 { 6 }");
    let (kind, native, _) = verdict(&sources, &["src/bin/view.rs"]);
    assert_eq!(kind, Kind::NativeChanging);
    assert_eq!(
        native,
        ["changed `show` in module `view` (src/bin/view.rs)"]
    );
}

#[test]
fn a_comment_or_layout_change_in_game_code_is_not_native_changing() {
    let after = TABLE.replace(
        "pub fn draw() -> u8 { 2 }",
        "// Draws.\n    pub fn draw()\n        -> u8 { 2 }",
    );
    let sources = crates().now("src/table.rs", &after);
    assert_eq!(
        verdict(&sources, &["src/table.rs"]).0,
        Kind::NotNativeChanging
    );
}

#[test]
fn rustdoc_that_lands_on_an_unchanged_neighbor_gets_an_advisory_note() {
    let before = r#"
        struct Table;
        impl Table {
            /// Returns the balance.
            fn balance() -> u8 { 49 }
            fn inspect() -> &'static str { "table" }
        }
    "#;
    let after = before.replace("fn balance() -> u8 { 49 }", "");
    let report = run(&table_change(before, &after), &["src/table.rs"]);

    assert_eq!(report.verdict.kind(), Kind::NativeChanging);
    assert!(report.run.is_empty());
    assert_eq!(
        report.verdict.notes,
        [
            "possible stale Rustdoc on `inspect` in `impl Table` in module `table` \
          (src/table.rs) matches the removed neighboring method `balance`"
        ]
    );
}

#[test]
fn rustdoc_that_follows_a_replacement_or_documents_a_rewritten_method_is_quiet() {
    let before = r#"
        struct Table;
        impl Table {
            /// Returns the balance.
            fn balance() -> u8 { 49 }
            fn inspect() -> &'static str { "table" }
        }
    "#;
    let attempts = [
        before.replace("fn balance()", "fn resource_balance()"),
        before.replace("fn balance() -> u8 { 49 }", "").replace(
            "fn inspect() -> &'static str { \"table\" }",
            "fn inspect() -> u8 { 49 }",
        ),
        before.replace(
            "/// Returns the balance.\n            fn balance() -> u8 { 49 }",
            "",
        ),
    ];
    for after in attempts {
        let report = run(&table_change(before, &after), &["src/table.rs"]);
        assert_eq!(report.verdict.kind(), Kind::NativeChanging);
        assert!(report.verdict.notes.is_empty(), "{after}");
    }
}

#[test]
fn new_and_removed_game_items_are_native_changing() {
    let after = TABLE.replace("pub fn draw() -> u8 { 2 }", "pub fn deal() -> u8 { 2 }");
    let sources = crates().now("src/table.rs", &after);
    let (kind, native, _) = verdict(&sources, &["src/table.rs"]);
    assert_eq!(kind, Kind::NativeChanging);
    assert_eq!(
        native,
        [
            "new `deal` in module `table` (src/table.rs)",
            "removed `draw` in module `table` (src/table.rs)"
        ]
    );
}

#[test]
fn a_new_game_module_file_is_native_changing() {
    let sources = crates()
        .now(
            "src/lib.rs",
            "pub mod table;\npub mod rules;\npub mod deck;",
        )
        .now("src/deck.rs", "pub fn shuffle() {}");
    let (kind, native, _) = verdict(&sources, &["src/deck.rs", "src/lib.rs"]);
    assert_eq!(kind, Kind::NativeChanging);
    assert_eq!(
        native,
        [
            "new `shuffle` in module `deck` (src/deck.rs)",
            "a module declaration changed in the crate root (src/lib.rs)"
        ]
    );
}

#[test]
fn a_new_cfg_test_module_is_not_native_changing() {
    let sources = crates()
        .now(
            "src/lib.rs",
            "pub mod table;\npub mod rules;\n#[cfg(test)]\nmod checks;",
        )
        .now("src/checks.rs", "#[test]\nfn checks() {}");
    let (kind, native, unclassified) = verdict(&sources, &["src/checks.rs", "src/lib.rs"]);
    assert_eq!(
        (kind, native, unclassified),
        (Kind::NotNativeChanging, vec![], vec![])
    );
}

#[test]
fn cfg_test_items_and_impl_items_in_game_modules_are_not_native_changing() {
    let before = format!(
        "{TABLE}\n    #[cfg(test)]\n    fn probe() -> u8 {{ 1 }}\n    pub struct Deck;\n    \
         impl Deck {{\n        pub fn size(&self) -> u8 {{ 9 }}\n        #[cfg(test)]\n        \
         fn peek(&self) -> u8 {{ 1 }}\n    }}"
    );
    let after = before
        .replace("fn probe() -> u8 { 1 }", "fn probe() -> u8 { 2 }")
        .replace("fn peek(&self) -> u8 { 1 }", "fn peek(&self) -> u8 { 2 }");
    let sources = crates()
        .now("src/table.rs", &after)
        .was("src/table.rs", &before);
    assert_eq!(
        verdict(&sources, &["src/table.rs"]).0,
        Kind::NotNativeChanging
    );
}

#[test]
fn an_item_gated_by_any_test_is_game_code() {
    let before =
        format!("{TABLE}\n    #[cfg(any(test, feature = \"review\"))]\n    fn probe() {{}}");
    let after = before.replace("fn probe() {}", "fn probe() { draw(); }");
    let sources = crates()
        .now("src/table.rs", &after)
        .was("src/table.rs", &before);
    let (kind, native, _) = verdict(&sources, &["src/table.rs"]);
    assert_eq!(kind, Kind::NativeChanging);
    assert_eq!(native, ["changed `probe` in module `table` (src/table.rs)"]);
}

#[test]
fn a_changed_inner_attribute_of_a_game_file_is_native_changing() {
    let sources = crates().now("src/bin/view.rs", &format!("#![allow(dead_code)]\n{VIEW}"));
    let (kind, native, _) = verdict(&sources, &["src/bin/view.rs"]);
    assert_eq!(kind, Kind::NativeChanging);
    assert_eq!(native, ["the inner attributes of src/bin/view.rs changed"]);
}

#[test]
fn game_code_that_does_not_parse_is_native_changing() {
    let sources = crates().now("src/bin/view.rs", "pub fn show( {");
    let (kind, native, _) = verdict(&sources, &["src/bin/view.rs"]);
    assert_eq!(kind, Kind::NativeChanging);
    assert_eq!(
        native,
        ["src/bin/view.rs: game code this tool cannot parse"]
    );
}

#[test]
fn a_base_that_does_not_parse_counts_every_game_item_as_new() {
    let sources = crates().was("src/bin/view.rs", "pub fn show( {");
    let (kind, native, _) = verdict(&sources, &["src/bin/view.rs"]);
    assert_eq!(kind, Kind::NativeChanging);
    assert_eq!(native, ["new `show` in module `view` (src/bin/view.rs)"]);
}

#[test]
fn a_file_game_code_includes_by_a_literal_path_is_native_changing() {
    let sources = crates().now("art/atlas/main.layout.json", "{\"x\": 1}");
    let (kind, native, _) = verdict(&sources, &["art/atlas/main.layout.json"]);
    assert_eq!(kind, Kind::NativeChanging);
    assert_eq!(
        native,
        [
            "art/atlas/main.layout.json: included by src/bin/cuba-libre.rs, which the app or the \
          native harness builds"
        ]
    );
}

#[test]
fn unclassified_paths_cannot_be_told_and_are_never_not_native_changing() {
    // Atlas files no include names, the manifest and a script.
    let changed = [
        "Cargo.toml",
        "art/atlas/Lato.ttf",
        "art/atlas/unused.png",
        "scripts/native",
    ];
    let mut sources = crates();
    for path in changed {
        sources = sources.now(path, "changed");
    }
    let (kind, native, unclassified) = verdict(&sources, &changed);
    assert_eq!(kind, Kind::CannotTell);
    assert!(native.is_empty(), "{native:?}");
    let reason = "neither a module of a crate this tool knows nor a file that game or harness \
                  code includes by a literal path";
    assert_eq!(
        unclassified,
        changed.map(|path| format!("{path}: {reason}"))
    );
}

#[test]
fn a_deleted_path_cannot_be_told() {
    let sources = crates().gone("art/atlas/unused.png");
    let (kind, _, unclassified) = verdict(&sources, &["art/atlas/unused.png"]);
    assert_eq!(kind, Kind::CannotTell);
    assert_eq!(
        unclassified,
        ["art/atlas/unused.png: deleted, so what built or read it is not known"]
    );
}

#[test]
fn changes_in_the_integration_crate_are_not_native_changing() {
    let sources = crates().now(
        "tests/integration/flow.rs",
        "#[test]\nfn flows() { assert!(true) }",
    );
    let (kind, native, unclassified) = verdict(&sources, &["tests/integration/flow.rs"]);
    assert_eq!(
        (kind, native, unclassified),
        (Kind::NotNativeChanging, vec![], vec![])
    );
}

/// Every module of `cuba-tools` is game code, one named `native_changes` included: that
/// module's exemption ended when its command moved to `cuba-dev` (#575).
#[test]
fn a_change_in_any_cuba_tools_module_is_native_changing() {
    let sources = crates().now(
        "src/bin/cuba-tools/native_changes.rs",
        "pub fn report() { todo!() }",
    );
    let (kind, native, unclassified) = verdict(&sources, &["src/bin/cuba-tools/native_changes.rs"]);
    assert_eq!(kind, Kind::NativeChanging);
    assert_eq!(native.len(), 1, "{native:?}");
    assert!(native[0].contains("`report`"), "{native:?}");
    assert_eq!(unclassified, Vec::<String>::new());
}

#[test]
fn native_changing_wins_over_cannot_tell_and_both_are_kept() {
    let sources = crates()
        .now("src/bin/view.rs", "pub fn show() -> u8 { 6 }")
        .now("Cargo.toml", "[package]\nname = \"x\"");
    let (kind, native, unclassified) = verdict(&sources, &["Cargo.toml", "src/bin/view.rs"]);
    assert_eq!(kind, Kind::NativeChanging);
    assert_eq!(native.len(), 1);
    assert_eq!(unclassified.len(), 1);
}

#[test]
fn the_rendering_ends_with_the_verdict_and_what_it_rests_on() {
    let guide = "(docs/agents/native-tests.md, \"Tickets and deliveries\")";
    let mut report = Report::default();
    assert!(render(&report, "abc").ends_with(&format!(
        "native-changing verdict: not native-changing {guide}\n"
    )));
    report.verdict.unclassified = vec!["Cargo.toml: why".into()];
    assert!(render(&report, "abc").ends_with(&format!(
        "native-changing verdict: cannot tell {guide}\n  cannot tell: Cargo.toml: why\n"
    )));
    report.verdict.native = vec!["changed `show` in module `view` (src/bin/view.rs)".into()];
    assert!(render(&report, "abc").ends_with(&format!(
        "native-changing verdict: native-changing {guide}\n  native-changing: changed `show` \
         in module `view` (src/bin/view.rs)\n  cannot tell: Cargo.toml: why\n"
    )));
}

#[test]
fn a_file_that_is_test_code_in_one_crate_and_game_code_in_another_is_game_code() {
    let lib = "pub mod table;\npub mod rules;\n#[cfg(test)]\nmod shared;";
    let binary = format!("{APP_BINARY}\n#[path = \"../shared.rs\"]\nmod shared;");
    let sources = crates()
        .both("src/lib.rs", lib)
        .both("src/bin/cuba-libre.rs", &binary)
        .now("src/shared.rs", "pub fn both() -> u8 { 2 }")
        .was("src/shared.rs", "pub fn both() -> u8 { 1 }");
    let (kind, native, _) = verdict(&sources, &["src/shared.rs"]);
    assert_eq!(kind, Kind::NativeChanging);
    assert_eq!(
        native,
        ["changed `both` in module `shared` (src/shared.rs)"]
    );
}

#[test]
fn an_included_file_outside_the_suite_inputs_is_a_note_not_a_verdict() {
    // `scripts/native` passes only suite inputs, which leave out `docs`, yet library code
    // includes `docs/player-instructions.md`. The verdict follows the suite pathspec (#392).
    let table = format!("{TABLE}\n    pub const GUIDE: &str = include_str!(\"../docs/guide.md\");");
    let sources = crates()
        .both("src/table.rs", &table)
        .now("docs/guide.md", "new words")
        .was("docs/guide.md", "old words")
        .both("docs/other.md", "unchanged");
    let report = run(&sources, &[]);
    assert_eq!(report.verdict.kind(), Kind::NotNativeChanging);
    assert!(
        report.verdict.native.is_empty(),
        "{:?}",
        report.verdict.native
    );
    assert_eq!(
        report.verdict.notes,
        [
            "docs/guide.md: included by src/table.rs, which the app or the native harness \
             builds, but the suite inputs leave it out; if the native suite reads it, add it to \
             them (the `among` pathspec in scripts/native)"
        ]
    );
}

#[test]
fn adding_an_include_of_a_path_outside_the_suite_inputs_is_native_changing() {
    // The included file itself never decides the verdict (#392); the game code that starts
    // including it does.
    let table = format!("{TABLE}\n    pub const GUIDE: &str = include_str!(\"../docs/guide.md\");");
    let sources = crates()
        .now("src/table.rs", &table)
        .was("src/table.rs", TABLE)
        .both("docs/guide.md", "words");
    let report = run(&sources, &["src/table.rs"]);
    assert_eq!(report.verdict.kind(), Kind::NativeChanging);
    assert_eq!(
        report.verdict.native,
        ["new `GUIDE` in module `table` (src/table.rs)"]
    );
    assert!(
        report.verdict.notes.is_empty(),
        "{:?}",
        report.verdict.notes
    );
}

#[test]
fn the_rendering_prints_notes_after_the_verdict_and_its_lines() {
    let mut report = Report::default();
    report.verdict.native = vec!["changed `show` in module `view` (src/bin/view.rs)".into()];
    report.verdict.unclassified = vec!["Cargo.toml: why".into()];
    report.verdict.notes = vec!["docs/guide.md: why".into()];
    assert!(render(&report, "abc").ends_with(
        "native-changing verdict: native-changing (docs/agents/native-tests.md, \"Tickets and \
         deliveries\")\n  native-changing: changed `show` in module `view` (src/bin/view.rs)\n  \
         cannot tell: Cargo.toml: why\nnote: docs/guide.md: why\n"
    ));
}

#[test]
fn a_file_the_harness_includes_is_native_changing() {
    let harness =
        format!("{HARNESS}\n    const PROBE: &str = include_str!(\"../art/probe.json\");");
    let sources = crates()
        .both(APP_ROOT, &harness)
        .now("art/probe.json", "{\"x\": 1}")
        .was("art/probe.json", "{}");
    let (kind, native, _) = verdict(&sources, &["art/probe.json"]);
    assert_eq!(kind, Kind::NativeChanging);
    assert_eq!(
        native,
        ["art/probe.json: included by tests/native.rs, which the app or the native harness builds"]
    );
}

#[test]
fn includes_in_attributes_count() {
    // An inner doc attribute and a `mod` item's attribute.
    let view = format!("#![doc = include_str!(\"../../art/view.md\")]\n{VIEW}");
    let lib =
        "pub mod table;\npub mod rules;\n#[doc = include_str!(\"../art/rules.md\")]\nmod notes {}";
    let sources = crates()
        .both("src/bin/view.rs", &view)
        .both("src/lib.rs", lib)
        .both("art/view.md", "a")
        .both("art/rules.md", "b");
    let (kind, native, _) = verdict(&sources, &["art/rules.md", "art/view.md"]);
    assert_eq!(kind, Kind::NativeChanging);
    assert_eq!(
        native,
        [
            "art/rules.md: included by src/lib.rs, which the app or the native harness builds",
            "art/view.md: included by src/bin/view.rs, which the app or the native harness builds"
        ]
    );
}

#[test]
fn a_non_literal_include_cannot_be_told() {
    let view = format!(
        "{VIEW}\nconst FONT: &[u8] = include_bytes!(concat!(\"../../art/\", \"Lato.ttf\"));"
    );
    let sources = crates().both("src/bin/view.rs", &view);
    let (kind, native, unclassified) = verdict(&sources, &[]);
    assert_eq!(kind, Kind::CannotTell);
    assert!(native.is_empty(), "{native:?}");
    assert_eq!(
        unclassified,
        [
            "src/bin/view.rs includes a file by a path that is not a literal, so whether that file \
          changed is not known"
        ]
    );
}

#[test]
fn removing_one_of_two_cfg_variants_with_one_name_is_native_changing() {
    let before = "#[cfg(feature = \"a\")]\npub fn show() -> u8 { 5 }\n\
                  #[cfg(not(feature = \"a\"))]\npub fn show() -> u8 { 6 }";
    let after = "#[cfg(not(feature = \"a\"))]\npub fn show() -> u8 { 6 }";
    let sources = crates()
        .now("src/bin/view.rs", after)
        .was("src/bin/view.rs", before);
    let (kind, native, _) = verdict(&sources, &["src/bin/view.rs"]);
    assert_eq!(kind, Kind::NativeChanging);
    assert_eq!(
        native,
        ["changed `show` in module `view` (src/bin/view.rs)"]
    );
}

#[test]
fn a_rust_file_in_no_known_crate_cannot_be_told() {
    // Such as a new binary: no root this tool walks declares it.
    let sources = crates().now("src/bin/cuba-new.rs", "fn main() {}");
    let (kind, _, unclassified) = verdict(&sources, &["src/bin/cuba-new.rs"]);
    assert_eq!(kind, Kind::CannotTell);
    assert_eq!(
        unclassified,
        [
            "src/bin/cuba-new.rs: neither a module of a crate this tool knows nor a file that game \
          or harness code includes by a literal path"
        ]
    );
}

#[test]
fn a_change_to_the_seat_command_the_harness_runs_is_native_changing() {
    let after = TOOLS.replace("fn seat() -> u32 { 180 }", "fn seat() -> u32 { 240 }");
    let sources = crates().now("src/bin/cuba-tools.rs", &after);
    let (kind, native, _) = verdict(&sources, &["src/bin/cuba-tools.rs"]);
    assert_eq!(kind, Kind::NativeChanging);
    assert_eq!(
        native,
        ["changed `seat` in the crate root (src/bin/cuba-tools.rs)"]
    );
}

#[test]
fn wider_selectors_map_table_paths_from_native_tests_doc() {
    let game_and_popover = wider_selectors(&[
        "src/game/garrison.rs".into(),
        "src/tabletop/popover.rs".into(),
    ]);
    assert_eq!(
        game_and_popover
            .iter()
            .map(|w| w.selector)
            .collect::<Vec<_>>(),
        [
            "focus_mark::native_focus_mark_is_on_what_enter_presses",
            "native_action_choice_matches_layout_and_briefs_every_option",
        ]
    );

    let rally = wider_selectors(&["src/game/paid_rally.rs".into()]);
    assert_eq!(
        rally.iter().map(|w| w.selector).collect::<Vec<_>>(),
        [
            "native_action_choice_matches_layout_and_briefs_every_option",
            "rally:: card_advance::native_paid_rally_",
        ]
    );

    assert!(wider_selectors(&["src/save.rs".into()]).is_empty());

    let report = Report {
        other: vec!["src/game/garrison.rs".into()],
        wider: wider_selectors(&["src/game/garrison.rs".into()]),
        ..Report::default()
    };
    let rendered = render(&report, "abc");
    assert!(
        rendered.contains(
            "wider focused selectors to check when their trigger applies \
             (docs/agents/native-tests.md):\n  \
             native_action_choice_matches_layout_and_briefs_every_option  \
             (src/game/garrison.rs changed"
        ),
        "{rendered}"
    );
}
