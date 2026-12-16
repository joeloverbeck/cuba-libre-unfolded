//! Which native regressions changed since a revision (#369), for `scripts/native --changed-since`.
//!
//! A regression is listed when it is new, when its own item changed, or when it names a changed
//! or removed item of the native test sources, an import included, directly or through other
//! test items. Names are matched without type or trait resolution: every visible test item of
//! that name counts, so a same-named item can add regressions to the list. Code can reach an
//! item without naming it: a trait method the compiler calls (`Drop::drop`, `Deref::deref`) or a
//! glob import. So a changed or removed trait-impl item, a changed glob import, a changed or
//! removed module declaration and any other change outside named items are always reported as
//! what this cannot tell, and so is a changed item no regression names. A deleted file is not
//! compared: each one is reported as what this cannot tell, a module file moved under an
//! unchanged declaration (`x.rs` to `x/mod.rs`) included. It is also listed with the changed
//! paths outside the native test sources, since those sources are the files that exist now.
//! Whether a path was deleted is decided without reading it. Requested choice IDs also add
//! regressions that quote one directly. Game-code changes themselves are reported as paths.
//! The report ends with the native-changing verdict
//! (#384), which the `verdict` module documents.
//!
//! The native test sources are the app's test crate (`tests/native.rs` and every module it
//! declares, `cfg`-gated ones included) and, in the library, each `#[cfg(test)]` module on the
//! path of a listed library regression, with its submodules.
use anyhow::Result;
use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt;
#[cfg(test)]
use std::path::Path;
pub use unfolded_dev_tools::source_analysis::{GitSources as Git, Sources};
use unfolded_dev_tools::source_analysis::{
    ItemName, Module, ModuleTree, TargetAnalysis, TestChange, Uncertain,
};

#[path = "native_changes/verdict.rs"]
mod verdict;
pub use verdict::{Kind, Verdict};

/// The app tests' crate root.
pub const APP_ROOT: &str = "tests/native.rs";
/// The library's crate root.
pub const LIBRARY_ROOT: &str = "src/lib.rs";

/// The test binary a regression runs in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    App,
    Library,
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Target::App => "app",
            Target::Library => "library",
        })
    }
}

/// A changed regression, and why it is listed.
#[derive(Debug, PartialEq, Eq)]
pub struct Selected {
    pub target: Target,
    pub name: String,
    pub reason: String,
}

/// A wider focused selector from `docs/agents/native-tests.md` whose trigger path changed.
#[derive(Debug, PartialEq, Eq)]
pub struct Wider {
    pub selector: &'static str,
    pub reason: String,
}

#[derive(Debug, Default)]
pub struct Report {
    /// Changed regressions in the runner's listing, in listing order per target.
    pub run: Vec<Selected>,
    /// Changed regressions the runner's listing lacks, such as a `cfg`-gated module's.
    pub unlisted: Vec<Selected>,
    /// What the analysis cannot resolve to regressions.
    pub uncertain: Vec<String>,
    /// Harness files with a changed or removed item other than a regression.
    pub harness: Vec<String>,
    /// Changed paths outside the native test sources, every deleted path included.
    pub other: Vec<String>,
    /// Wider focused selectors mapped from `other` (`docs/agents/native-tests.md`).
    pub wider: Vec<Wider>,
    /// Whether the change is native-changing.
    pub verdict: Verdict,
}

/// Finds affected regressions. `changed` holds paths that differ from the base; `app` and
/// `library` are the listings. Requested choices also match string literals in test bodies.
pub fn analyse(
    sources: &dyn Sources,
    changed: &[String],
    app: &[String],
    library: &[String],
    choices: &[String],
) -> Result<Report> {
    let changed: BTreeSet<&str> = changed.iter().map(String::as_str).collect();
    let mut report = Report::default();
    let mut test_files = BTreeSet::new();
    let mut mixed_files = BTreeSet::new();
    for (target, listing) in [(Target::App, app), (Target::Library, library)] {
        let mut tree = ModuleTree::new(sources);
        let roots = match target {
            Target::App => vec![Module::root(APP_ROOT)],
            Target::Library => {
                let mut roots = BTreeMap::new();
                for name in listing {
                    match scope_root(&mut tree, name)? {
                        Some(at) => {
                            roots.insert(at.path().to_vec(), at);
                        }
                        None => report.uncertain.push(format!(
                            "listed library regression `{name}` is not inside a `#[cfg(test)]` \
                             module this tool can read; it is not listed"
                        )),
                    }
                }
                roots.into_values().collect()
            }
        };
        let analysis = tree.analyse_target(&roots, &changed)?;
        select(target, listing, choices, &analysis, &mut report);
        test_files.extend(analysis.test_files);
        // A file holding a `#[cfg(test)]` module may also hold game code.
        for (file, mods) in &analysis.mixed_files {
            mixed_files.insert(file.clone());
            if changed.contains(file.as_str()) && tree.outside_changed(file, mods)? {
                report.other.push(file.clone());
            }
        }
    }
    report.verdict = verdict::judge(sources, &changed)?;
    for path in changed {
        // A deleted file is never among the files the walk read, so it is also listed below.
        if !sources.present(path)? {
            report.uncertain.push(format!(
                "{path} was deleted; it is not compared, so regressions that reached what it \
                 held are not listed"
            ));
        }
        if !test_files.contains(path) && !mixed_files.contains(path) {
            report.other.push(path.to_string());
        }
    }
    report.other.sort();
    report.other.dedup();
    report.wider = wider_selectors(&report.other);
    Ok(report)
}

/// Maps changed non-test paths to the wider focused selectors table in
/// `docs/agents/native-tests.md` (#551 retro).
fn wider_selectors(other: &[String]) -> Vec<Wider> {
    let mut out = Vec::new();
    let matching = |pred: fn(&str) -> bool| -> Vec<&str> {
        other
            .iter()
            .map(String::as_str)
            .filter(|p| pred(p))
            .collect()
    };
    let focus = matching(|p| matches!(p, "src/tabletop/choice.rs" | "src/tabletop/popover.rs"));
    if !focus.is_empty() {
        out.push(Wider {
            selector: "focus_mark::native_focus_mark_is_on_what_enter_presses",
            reason: format!(
                "{} changed (when map_focusable, pieces_focusable, or Tab stops changed)",
                focus.join(", ")
            ),
        });
    }
    let opening = matching(|p| {
        matches!(
            p,
            "src/game.rs" | "src/faction_seats/brief.rs" | "src/tabletop/choice.rs"
        ) || (p.starts_with("src/game/") && p.ends_with(".rs"))
    });
    if !opening.is_empty() {
        out.push(Wider {
            selector: "native_action_choice_matches_layout_and_briefs_every_option",
            reason: format!(
                "{} changed (when an opening action's playability or status pill changed)",
                opening.join(", ")
            ),
        });
    }
    let rally = matching(|p| matches!(p, "src/game/rally.rs" | "src/game/paid_rally.rs"));
    if !rally.is_empty() {
        out.push(Wider {
            selector: "rally:: card_advance::native_paid_rally_",
            reason: format!(
                "{} changed (when Rally serialized shapes changed)",
                rally.join(", ")
            ),
        });
    }
    out
}

/// Follows a listed library name's modules to the first `#[cfg(test)]` one.
fn scope_root(tree: &mut ModuleTree<'_>, name: &str) -> Result<Option<Module>> {
    let segments: Vec<&str> = name.split("::").collect();
    let mut at = Module::root(LIBRARY_ROOT);
    for segment in &segments[..segments.len() - 1] {
        let Some(declared) = tree
            .children(&at)?
            .into_iter()
            .find(|child| child.name == *segment)
        else {
            return Ok(None);
        };
        let Some(child) = declared.module else {
            return Ok(None);
        };
        if declared.cfg_test {
            return Ok(Some(child));
        }
        at = child;
    }
    Ok(None)
}

fn select(
    target: Target,
    listing: &[String],
    choices: &[String],
    analysis: &TargetAnalysis,
    report: &mut Report,
) {
    for case in &analysis.uncertain {
        report.uncertain.push(match case {
            Uncertain::OutsideNamedItems { file, module } => {
                let display = if module.is_empty() {
                    "crate root".to_string()
                } else {
                    module.join("::")
                };
                format!(
                    "{file}: module `{display}` changed outside its named items (an item-level \
                     macro call, a glob import or similar); the regressions it affects are not \
                     listed"
                )
            }
            Uncertain::ModuleDeclarationChanged { file, name } => format!(
                "{file}: the declaration of module `{name}` changed (such as its `#[path]` or \
                 `cfg`); the regressions it affects are not listed"
            ),
            Uncertain::ModuleDeclarationRemoved { file, name } => format!(
                "{file}: the declaration of module `{name}` was removed; regressions that \
                 reached its items under other names are not listed"
            ),
        });
    }

    let listed: HashMap<&str, usize> = listing
        .iter()
        .enumerate()
        .map(|(i, n)| (n.as_str(), i))
        .collect();
    let mut found_listed = HashSet::new();
    let mut used = HashSet::new();
    let mut run = Vec::new();
    for test in &analysis.tests {
        if !test.ignored {
            continue;
        }
        let name = test.qualified_name();
        let position = listed.get(name.as_str()).copied();
        if position.is_some() {
            found_listed.insert(name.clone());
        }
        used.extend(test.reached_helpers.iter().copied());
        let reason = match test.change {
            Some(TestChange::New) => "new".to_string(),
            Some(TestChange::Body) => "body changed".to_string(),
            None if test.reached_helpers.is_empty() && test.reached_removed.is_empty() => {
                if choices.is_empty() {
                    continue;
                }
                let choice = syn::parse_str::<syn::ItemFn>(&test.tokens)
                    .ok()
                    .and_then(|item| matching_choice(item.block.to_token_stream(), choices));
                let Some(choice) = choice else { continue };
                format!("quotes choice `{choice}`")
            }
            None => {
                let mut items: Vec<String> = test
                    .reached_helpers
                    .iter()
                    .map(|&idx| {
                        let helper = &analysis.changed_helpers[idx];
                        describe_in_file(&helper.item, &helper.file)
                    })
                    .collect();
                items.extend(test.reached_removed.iter().map(|&idx| {
                    let removed = &analysis.removed_items[idx];
                    format!("removed {}", describe_in_file(&removed.item, &removed.file))
                }));
                let more = items.len().saturating_sub(3);
                items.truncate(3);
                let mut text = format!("names {}", items.join(", "));
                if more > 0 {
                    text.push_str(&format!(" and {more} more"));
                }
                text
            }
        };
        let selected = Selected {
            target,
            name,
            reason,
        };
        match position {
            Some(p) => run.push((p, selected)),
            None => report.unlisted.push(selected),
        }
    }
    run.sort_by_key(|(p, _)| *p);
    report.run.extend(run.into_iter().map(|(_, s)| s));
    for name in listing {
        if !found_listed.contains(name) {
            report.uncertain.push(format!(
                "{target}: listed regression `{name}` was not found in the sources this tool \
                 reads; it is not listed"
            ));
        }
    }
    let mut harness = BTreeSet::new();
    for (idx, helper) in analysis.changed_helpers.iter().enumerate() {
        if helper.in_root {
            harness.insert(helper.file.clone());
        }
        if helper.trait_impl {
            report.uncertain.push(format!(
                "changed {}: the compiler can call a trait's item where no code names it, so \
                 regressions that reach it only that way are not listed",
                describe_in_file(&helper.item, &helper.file)
            ));
        } else if !used.contains(&idx) {
            report.uncertain.push(format!(
                "changed {}: no regression's code names it, so the regressions it affects, \
                 if any, are not listed",
                describe_in_file(&helper.item, &helper.file)
            ));
        }
    }
    for removed in &analysis.removed_items {
        if removed.in_root {
            harness.insert(removed.file.clone());
        }
        if removed.trait_impl {
            report.uncertain.push(format!(
                "removed {}: the compiler could call a trait's item where no code names it, so \
                 regressions that reached it only that way are not listed",
                describe_in_file(&removed.item, &removed.file)
            ));
        }
    }
    report.harness.extend(harness);
}

fn describe(item: &ItemName) -> String {
    match item {
        ItemName::Import(name) => format!("import `{name}`"),
        ItemName::Impl { owner, name } => format!("`{name}` in `{owner}`"),
        ItemName::Module(name) => format!("`{name}`"),
    }
}

fn describe_in_file(item: &ItemName, file: &str) -> String {
    format!("{} ({file})", describe(item))
}

/// Match a choice literal as written or with the component or revision prefix used by the seat.
fn matching_choice(tokens: TokenStream, choices: &[String]) -> Option<&str> {
    tokens.into_iter().find_map(|token| match token {
        TokenTree::Group(group) => matching_choice(group.stream(), choices),
        TokenTree::Literal(literal) => {
            let value = syn::parse_str::<syn::LitStr>(&literal.to_string())
                .ok()?
                .value();
            let action = value.split_once(':').and_then(|(prefix, action)| {
                (matches!(prefix, "option" | "step") || prefix.parse::<u64>().is_ok())
                    .then_some(action)
            });
            choices
                .iter()
                .find(|choice| **choice == value || action == Some(choice.as_str()))
                .map(String::as_str)
        }
        _ => None,
    })
}

fn rows(out: &mut String, selected: &[Selected]) {
    for s in selected {
        out.push_str(&format!(
            "  {:<8} {}  ({})\n",
            s.target.to_string(),
            s.name,
            s.reason
        ));
    }
}

/// The report as `scripts/native --changed-since` prints it.
pub fn render(report: &Report, since: &str) -> String {
    let mut out = String::new();
    let count = report.run.len();
    let unit = if count == 1 {
        "regression"
    } else {
        "regressions"
    };
    out.push_str(&format!(
        "changed since {since}: {count} native {unit} to run alone\n"
    ));
    rows(&mut out, &report.run);
    if !report.unlisted.is_empty() {
        out.push_str(
            "affected but not in the runner's listing (run each with its catalogue command, \
             docs/agents/native-tests.md):\n",
        );
        rows(&mut out, &report.unlisted);
    }
    if !report.uncertain.is_empty() {
        out.push_str("cannot tell:\n");
        for line in &report.uncertain {
            out.push_str(&format!("  {line}\n"));
        }
    }
    for file in &report.harness {
        out.push_str(&format!(
            "harness changed in {file}: a harness change also needs a complete one-worker run \
             (docs/agents/native-tests.md, \"Evidence for exact review\")\n"
        ));
    }
    if !report.other.is_empty() {
        out.push_str(
            "changed outside the native tests; regressions these reach are not listed, so also \
             run the wider focused selectors; for delivery, see the native-changing verdict \
             below:\n",
        );
        for path in &report.other {
            out.push_str(&format!("  {path}\n"));
        }
    }
    if !report.wider.is_empty() {
        out.push_str(
            "wider focused selectors to check when their trigger applies \
             (docs/agents/native-tests.md):\n",
        );
        for w in &report.wider {
            out.push_str(&format!("  {}  ({})\n", w.selector, w.reason));
        }
    }
    let verdict = match report.verdict.kind() {
        Kind::NativeChanging => "native-changing",
        Kind::CannotTell => "cannot tell",
        Kind::NotNativeChanging => "not native-changing",
    };
    out.push_str(&format!(
        "native-changing verdict: {verdict} (docs/agents/native-tests.md, \"Tickets and \
         deliveries\")\n"
    ));
    for line in &report.verdict.native {
        out.push_str(&format!("  native-changing: {line}\n"));
    }
    for line in &report.verdict.unclassified {
        out.push_str(&format!("  cannot tell: {line}\n"));
    }
    for line in &report.verdict.notes {
        out.push_str(&format!("note: {line}\n"));
    }
    out
}

/// One `TARGET<TAB>NAME` line per regression to run.
pub fn names(report: &Report) -> String {
    report
        .run
        .iter()
        .map(|s| format!("{}\t{}\n", s.target, s.name))
        .collect()
}

#[cfg(test)]
#[path = "native_changes/tests.rs"]
mod tests;
