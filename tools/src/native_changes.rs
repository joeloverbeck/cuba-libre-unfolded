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
use anyhow::{Context, Result, bail};
use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt;
use std::path::Path;
use unfolded_dev_tools::helper_reachability::{
    Item, ItemId as At, Reached, ReferenceIndex, Removed as RemovedItem,
};

#[path = "native_changes/verdict.rs"]
mod verdict;
pub use verdict::{Kind, Verdict};

/// The app tests' crate root.
pub const APP_ROOT: &str = "tests/native.rs";
/// The library's crate root.
pub const LIBRARY_ROOT: &str = "src/lib.rs";

/// The two versions of the files being compared.
pub trait Sources {
    /// The file's text now, or `None` when it does not exist.
    fn current(&self, path: &str) -> Result<Option<String>>;
    /// The file's text at the base revision, or `None` when it did not exist there.
    fn base(&self, path: &str) -> Result<Option<String>>;
    /// Whether anything but a directory is at the path now: for a tracked path, a file or a
    /// symlink. A changed path can be an image or a font, so this never reads the file.
    fn present(&self, path: &str) -> Result<bool>;
    /// Whether the file differs from the base. An included file can be a font, so this never
    /// reads it as text.
    fn differs(&self, path: &str) -> Result<bool>;
}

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
        let mut walk = Walk::new(sources);
        match target {
            Target::App => walk.unit(&ModuleAt::root(APP_ROOT), true)?,
            Target::Library => {
                let mut roots = BTreeMap::new();
                for name in listing {
                    match walk.scope_root(name)? {
                        Some(at) => {
                            roots.insert(at.module.clone(), at);
                        }
                        None => report.uncertain.push(format!(
                            "listed library regression `{name}` is not inside a `#[cfg(test)]` \
                             module this tool can read; it is not listed"
                        )),
                    }
                }
                for at in roots.values() {
                    walk.unit(at, true)?;
                }
            }
        }
        let graph = Graph::new(&walk.units, &changed, sources, &mut report)?;
        graph.select(target, listing, choices, &mut report);
        for unit in &walk.units {
            if unit.at.inline.is_empty() {
                test_files.insert(unit.at.file.clone());
            }
        }
        // A file holding a `#[cfg(test)]` module may also hold game code.
        for (file, mods) in &walk.scoped_inline {
            mixed_files.insert(file.clone());
            if changed.contains(file.as_str())
                && outside_text(sources.current(file)?, mods)?
                    != outside_text(sources.base(file)?, mods)?
            {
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
    Ok(report)
}

/// Where a module's items are: its file, the inline `mod` blocks inside that file, and its path
/// in the crate.
#[derive(Clone)]
struct ModuleAt {
    file: String,
    /// Whether the file's own modules live beside it (`lib.rs`, `mod.rs`, a crate root or a
    /// `#[path]` file) rather than in a directory named after it.
    mod_rs: bool,
    inline: Vec<String>,
    module: Vec<String>,
}

impl ModuleAt {
    fn root(file: &str) -> Self {
        ModuleAt {
            file: file.to_string(),
            mod_rs: true,
            inline: Vec::new(),
            module: Vec::new(),
        }
    }

    fn inline_child(&self, name: &str) -> Self {
        let mut child = self.clone();
        child.inline.push(name.to_string());
        child.module.push(name.to_string());
        child
    }

    fn file_child(&self, name: &str, file: String, mod_rs: bool) -> Self {
        let mut module = self.module.clone();
        module.push(name.to_string());
        ModuleAt {
            file,
            mod_rs,
            inline: Vec::new(),
            module,
        }
    }

    fn display(&self) -> String {
        if self.module.is_empty() {
            "crate root".to_string()
        } else {
            self.module.join("::")
        }
    }
}

/// One module's items: a whole file, or an inline `mod` block inside one.
struct Unit {
    at: ModuleAt,
    /// Whether this module roots the walked scope (the harness).
    root: bool,
    items: Items,
}

#[derive(Default)]
struct Items {
    symbols: Vec<Symbol>,
    /// Token text of items that are neither named nor declarations, such as item-level macro
    /// calls and glob imports.
    rest: String,
    /// Each `mod` declaration's attributes, visibility and name.
    declarations: BTreeMap<String, String>,
}

/// What holds an item other than its module.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Owner {
    /// The `impl` header of a method or associated item.
    Impl(String),
    /// A `use` that imports the name.
    Use,
}

struct Symbol {
    name: String,
    owner: Option<Owner>,
    tokens: String,
    /// Visible outside its module's subtree.
    public: bool,
    /// An item of a trait implementation, which the compiler can call where no code names it.
    traited: bool,
    test: bool,
    ignored: bool,
    /// Every identifier in the item.
    names: HashSet<String>,
}

impl Symbol {
    fn new(name: String, tokens: &TokenStream, public: bool, attrs: &[syn::Attribute]) -> Self {
        let mut names = HashSet::new();
        identifiers(tokens.clone(), &mut names);
        Symbol {
            name,
            owner: None,
            tokens: tokens.to_string(),
            public,
            traited: false,
            test: has_attribute(attrs, "test"),
            ignored: has_attribute(attrs, "ignore"),
            names,
        }
    }
}

struct Walk<'a> {
    sources: &'a dyn Sources,
    parsed: HashMap<String, syn::File>,
    units: Vec<Unit>,
    /// Files whose `#[cfg(test)]` inline modules root a library scope, with those modules.
    scoped_inline: BTreeMap<String, Vec<Vec<String>>>,
}

impl<'a> Walk<'a> {
    fn new(sources: &'a dyn Sources) -> Self {
        Walk {
            sources,
            parsed: HashMap::new(),
            units: Vec::new(),
            scoped_inline: BTreeMap::new(),
        }
    }

    /// The items of a module.
    fn items(&mut self, at: &ModuleAt) -> Result<Vec<syn::Item>> {
        if !self.parsed.contains_key(&at.file) {
            let Some(text) = self.sources.current(&at.file)? else {
                bail!("{} is declared as a module but does not exist", at.file);
            };
            let file = syn::parse_file(&text).with_context(|| format!("parsing {}", at.file))?;
            self.parsed.insert(at.file.clone(), file);
        }
        inline_items(&self.parsed[&at.file].items, &at.inline)
            .with_context(|| format!("{} has no inline module {}", at.file, at.inline.join("::")))
    }

    /// Follows a listed library name's modules to the first `#[cfg(test)]` one.
    fn scope_root(&mut self, name: &str) -> Result<Option<ModuleAt>> {
        let segments: Vec<&str> = name.split("::").collect();
        let mut at = ModuleAt::root(LIBRARY_ROOT);
        for segment in &segments[..segments.len() - 1] {
            let items = self.items(&at)?;
            let Some(declared) = items.iter().find_map(|item| match item {
                syn::Item::Mod(m) if m.ident == segment => Some(m.clone()),
                _ => None,
            }) else {
                return Ok(None);
            };
            at = match self.child(&at, &declared)? {
                Some(child) => child,
                None => return Ok(None),
            };
            if is_cfg_test(&declared.attrs) {
                if !at.inline.is_empty() {
                    self.scoped_inline
                        .entry(at.file.clone())
                        .or_default()
                        .push(at.inline.clone());
                }
                return Ok(Some(at));
            }
        }
        Ok(None)
    }

    /// The module a `mod` item declares, or `None` when its file does not exist.
    fn child(&mut self, at: &ModuleAt, declared: &syn::ItemMod) -> Result<Option<ModuleAt>> {
        let name = declared.ident.to_string();
        if declared.content.is_some() {
            return Ok(Some(at.inline_child(&name)));
        }
        let parent = Path::new(&at.file).parent().unwrap_or(Path::new(""));
        let mut directory = if at.mod_rs {
            parent.to_path_buf()
        } else {
            parent.join(Path::new(&at.file).file_stem().unwrap_or_default())
        };
        for m in &at.inline {
            directory = directory.join(m);
        }
        if let Some(path) = path_attribute(&declared.attrs) {
            // Outside inline modules a `#[path]` is relative to the declaring file's directory.
            let base = if at.inline.is_empty() {
                parent.to_path_buf()
            } else {
                directory
            };
            return Ok(Some(at.file_child(
                &name,
                normalize(&base.join(path)),
                true,
            )));
        }
        let flat = slash(&directory.join(format!("{name}.rs")));
        if self.sources.current(&flat)?.is_some() {
            return Ok(Some(at.file_child(&name, flat, false)));
        }
        let nested = slash(&directory.join(&name).join("mod.rs"));
        if self.sources.current(&nested)?.is_some() {
            return Ok(Some(at.file_child(&name, nested, true)));
        }
        Ok(None)
    }

    /// Collects a module and every module below it.
    fn unit(&mut self, at: &ModuleAt, root: bool) -> Result<()> {
        let items = self.items(at)?;
        self.units.push(Unit {
            at: at.clone(),
            root,
            items: collect(&items),
        });
        for item in &items {
            let syn::Item::Mod(declared) = item else {
                continue;
            };
            let Some(child) = self.child(at, declared)? else {
                bail!(
                    "cannot find the file of module `{}` declared in {}",
                    declared.ident,
                    at.file
                );
            };
            self.unit(&child, false)?;
        }
        Ok(())
    }
}

/// The path with `.` and `..` resolved, as repository paths are written: `src/lib.rs` declares
/// `#[path = "../tests/support/…"]` modules.
fn normalize(path: &Path) -> String {
    let mut out = std::path::PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other),
        }
    }
    slash(&out)
}

fn slash(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn inline_items(items: &[syn::Item], inline: &[String]) -> Option<Vec<syn::Item>> {
    let Some((first, others)) = inline.split_first() else {
        return Some(items.to_vec());
    };
    items.iter().find_map(|item| match item {
        syn::Item::Mod(m) if m.ident == first => m
            .content
            .as_ref()
            .and_then(|(_, inner)| inline_items(inner, others)),
        _ => None,
    })
}

fn is_cfg_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("cfg")
            && matches!(&a.meta, syn::Meta::List(list) if list.tokens.to_string() == "test")
    })
}

fn path_attribute(attrs: &[syn::Attribute]) -> Option<String> {
    attrs.iter().find_map(|a| match &a.meta {
        syn::Meta::NameValue(nv) if nv.path.is_ident("path") => match &nv.value {
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(s),
                ..
            }) => Some(s.value()),
            _ => None,
        },
        _ => None,
    })
}

fn has_attribute(attrs: &[syn::Attribute], name: &str) -> bool {
    attrs.iter().any(|a| a.path().is_ident(name))
}

fn attributes_text(attrs: &[syn::Attribute]) -> String {
    attrs
        .iter()
        .map(|a| a.to_token_stream().to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

fn impl_header(item: &syn::ItemImpl) -> String {
    let mut header = item.clone();
    header.items.clear();
    header.to_token_stream().to_string()
}

fn impl_owner(item: &syn::ItemImpl) -> String {
    let ty = item.self_ty.to_token_stream();
    match &item.trait_ {
        Some((_, path, _)) => format!("impl {} for {ty}", path.to_token_stream()),
        None => format!("impl {ty}"),
    }
}

/// A module's named items, imported names, `mod` declarations and remaining items.
fn collect(items: &[syn::Item]) -> Items {
    let mut out = Items::default();
    let public = |v: &syn::Visibility| !matches!(v, syn::Visibility::Inherited);
    for item in items {
        let tokens = item.to_token_stream();
        let named: Option<(&syn::Ident, bool, &[syn::Attribute])> = match item {
            syn::Item::Fn(f) => Some((&f.sig.ident, public(&f.vis), &f.attrs)),
            syn::Item::Const(c) => Some((&c.ident, public(&c.vis), &[])),
            syn::Item::Static(s) => Some((&s.ident, public(&s.vis), &[])),
            syn::Item::Struct(s) => Some((&s.ident, public(&s.vis), &[])),
            syn::Item::Enum(e) => Some((&e.ident, public(&e.vis), &[])),
            syn::Item::Union(u) => Some((&u.ident, public(&u.vis), &[])),
            syn::Item::Type(t) => Some((&t.ident, public(&t.vis), &[])),
            syn::Item::Trait(t) => Some((&t.ident, public(&t.vis), &[])),
            // `macro_rules!` is in scope textually after its definition: treat it as public.
            syn::Item::Macro(syn::ItemMacro {
                ident: Some(ident), ..
            }) => Some((ident, true, &[])),
            _ => None,
        };
        if let Some((ident, public, attrs)) = named {
            out.symbols
                .push(Symbol::new(ident.to_string(), &tokens, public, attrs));
            continue;
        }
        match item {
            syn::Item::Impl(i) => {
                let header = impl_header(i);
                let owner = impl_owner(i);
                let traited = i.trait_.is_some();
                for inner in &i.items {
                    let (ident, vis) = match inner {
                        syn::ImplItem::Fn(f) => (&f.sig.ident, &f.vis),
                        syn::ImplItem::Const(c) => (&c.ident, &c.vis),
                        syn::ImplItem::Type(t) => (&t.ident, &t.vis),
                        _ => {
                            out.rest.push_str(&inner.to_token_stream().to_string());
                            continue;
                        }
                    };
                    let mut s = Symbol::new(
                        ident.to_string(),
                        &inner.to_token_stream(),
                        traited || public(vis),
                        &[],
                    );
                    // A changed header changes every item under it.
                    s.tokens = format!("{header} {}", s.tokens);
                    s.owner = Some(Owner::Impl(owner.clone()));
                    s.traited = traited;
                    out.symbols.push(s);
                }
            }
            syn::Item::Use(u) => {
                let mut leaves = Vec::new();
                let mut globs = Vec::new();
                let leading = if u.leading_colon.is_some() { "::" } else { "" };
                use_leaves(&u.tree, leading.to_string(), &mut leaves, &mut globs);
                let prefix = format!(
                    "{} {} use",
                    attributes_text(&u.attrs),
                    u.vis.to_token_stream()
                );
                for (name, path) in leaves {
                    let text: TokenStream = path.parse().unwrap_or_default();
                    let mut s = Symbol::new(name, &text, public(&u.vis), &[]);
                    s.tokens = format!("{prefix} {path}");
                    s.owner = Some(Owner::Use);
                    out.symbols.push(s);
                }
                for glob in globs {
                    out.rest.push_str(&format!("{prefix} {glob};"));
                }
            }
            syn::Item::Mod(m) => {
                let declaration = format!(
                    "{} {} mod {}",
                    attributes_text(&m.attrs),
                    m.vis.to_token_stream(),
                    m.ident
                );
                out.declarations.insert(m.ident.to_string(), declaration);
            }
            _ => out.rest.push_str(&tokens.to_string()),
        }
    }
    out
}

/// Each name a `use` tree brings into scope with its full path, and each glob's path.
fn use_leaves(
    tree: &syn::UseTree,
    prefix: String,
    leaves: &mut Vec<(String, String)>,
    globs: &mut Vec<String>,
) {
    match tree {
        syn::UseTree::Path(p) => {
            use_leaves(&p.tree, format!("{prefix}{}::", p.ident), leaves, globs)
        }
        syn::UseTree::Name(n) => {
            // `a::x::{self}` brings in `x`.
            let name = match n.ident.to_string().as_str() {
                "self" => prefix
                    .trim_end_matches("::")
                    .rsplit("::")
                    .next()
                    .unwrap_or_default()
                    .to_string(),
                other => other.to_string(),
            };
            leaves.push((name, format!("{prefix}{}", n.ident)))
        }
        syn::UseTree::Rename(r) => leaves.push((
            r.rename.to_string(),
            format!("{prefix}{} as {}", r.ident, r.rename),
        )),
        syn::UseTree::Glob(_) => globs.push(format!("{prefix}*")),
        syn::UseTree::Group(g) => {
            for t in &g.items {
                use_leaves(t, prefix.clone(), leaves, globs);
            }
        }
    }
}

fn identifiers(tokens: TokenStream, names: &mut HashSet<String>) {
    for tree in tokens {
        match tree {
            TokenTree::Ident(ident) => {
                names.insert(ident.to_string());
            }
            TokenTree::Group(g) => identifiers(g.stream(), names),
            _ => {}
        }
    }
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

/// A file's token text without the given inline modules.
fn outside_text(text: Option<String>, mods: &[Vec<String>]) -> Result<String> {
    let Some(text) = text else {
        return Ok(String::new());
    };
    let mut file = syn::parse_file(&text)?;
    for path in mods {
        remove_inline(&mut file.items, path);
    }
    Ok(file.to_token_stream().to_string())
}

fn remove_inline(items: &mut Vec<syn::Item>, path: &[String]) {
    let Some((first, others)) = path.split_first() else {
        return;
    };
    if others.is_empty() {
        items.retain(
            |item| !matches!(item, syn::Item::Mod(m) if m.ident == first && m.content.is_some()),
        );
        return;
    }
    for item in items {
        if let syn::Item::Mod(m) = item
            && m.ident == first
            && let Some((_, inner)) = &mut m.content
        {
            remove_inline(inner, others);
        }
    }
}

/// How an item differs from the base.
#[derive(Clone, Copy)]
enum Change {
    New,
    Body,
}

impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Change::New => "new",
            Change::Body => "body changed",
        })
    }
}

/// An item the base had and the current sources lack.
struct Removed {
    module: Vec<String>,
    file: String,
    name: String,
    public: bool,
    root: bool,
    traited: bool,
    description: String,
}

struct Graph<'u> {
    units: &'u [Unit],
    changed: HashMap<At, Change>,
    removed: Vec<Removed>,
    references: ReferenceIndex<'u>,
}

impl<'u> Graph<'u> {
    fn new(
        units: &'u [Unit],
        changed_paths: &BTreeSet<&str>,
        sources: &dyn Sources,
        report: &mut Report,
    ) -> Result<Self> {
        let mut changed = HashMap::new();
        let mut removed = Vec::new();
        let mut bases: HashMap<&str, Option<syn::File>> = HashMap::new();
        for (u, unit) in units.iter().enumerate() {
            if !changed_paths.contains(unit.at.file.as_str()) {
                continue;
            }
            if !bases.contains_key(unit.at.file.as_str()) {
                let parsed = match sources.base(&unit.at.file)? {
                    // A base that does not parse counts as absent: every item is new.
                    Some(text) => syn::parse_file(&text).ok(),
                    None => None,
                };
                bases.insert(&unit.at.file, parsed);
            }
            let base_items = bases[unit.at.file.as_str()]
                .as_ref()
                .and_then(|f| inline_items(&f.items, &unit.at.inline))
                .unwrap_or_default();
            let base = collect(&base_items);
            let base_symbols: HashMap<(&Option<Owner>, &str), &Symbol> = base
                .symbols
                .iter()
                .map(|s| ((&s.owner, s.name.as_str()), s))
                .collect();
            let mut current = HashSet::new();
            for (i, s) in unit.items.symbols.iter().enumerate() {
                current.insert((&s.owner, s.name.as_str()));
                match base_symbols.get(&(&s.owner, s.name.as_str())) {
                    None => {
                        changed.insert((u, i), Change::New);
                    }
                    Some(b) if b.tokens != s.tokens => {
                        changed.insert((u, i), Change::Body);
                    }
                    Some(_) => {}
                }
            }
            for s in &base.symbols {
                if !current.contains(&(&s.owner, s.name.as_str())) {
                    removed.push(Removed {
                        module: unit.at.module.clone(),
                        file: unit.at.file.clone(),
                        name: s.name.clone(),
                        public: s.public,
                        root: unit.root,
                        traited: s.traited,
                        description: format!("removed {} ({})", describe(s), unit.at.file),
                    });
                }
            }
            if base.rest != unit.items.rest {
                report.uncertain.push(format!(
                    "{}: module `{}` changed outside its named items (an item-level macro call, \
                     a glob import or similar); the regressions it affects are not listed",
                    unit.at.file,
                    unit.at.display()
                ));
            }
            for (name, declaration) in &unit.items.declarations {
                if base
                    .declarations
                    .get(name)
                    .is_some_and(|before| before != declaration)
                {
                    report.uncertain.push(format!(
                        "{}: the declaration of module `{name}` changed (such as its `#[path]` or \
                         `cfg`); the regressions it affects are not listed",
                        unit.at.file
                    ));
                }
            }
            for name in base.declarations.keys() {
                if !unit.items.declarations.contains_key(name) {
                    report.uncertain.push(format!(
                        "{}: the declaration of module `{name}` was removed; regressions that \
                         reached its items under other names are not listed",
                        unit.at.file
                    ));
                }
            }
        }
        let references = ReferenceIndex::new(units.iter().enumerate().flat_map(|(u, unit)| {
            unit.items
                .symbols
                .iter()
                .enumerate()
                .map(move |(i, symbol)| ((u, i), symbol.name.as_str()))
        }));
        Ok(Graph {
            units,
            changed,
            removed,
            references,
        })
    }

    fn symbol(&self, at: At) -> &Symbol {
        &self.units[at.0].items.symbols[at.1]
    }

    fn reached(&self, start: At) -> Reached {
        let item = |at: At| {
            let symbol = self.symbol(at);
            Item {
                module: &self.units[at.0].at.module,
                names: &symbol.names,
                public: symbol.public,
                changed_helper: self.changed.contains_key(&at) && !symbol.test,
            }
        };
        let removed = self.removed.iter().map(|removed| RemovedItem {
            name: &removed.name,
            module: &removed.module,
            public: removed.public,
        });
        self.references.reached(start, item, removed)
    }

    fn describe(&self, at: At) -> String {
        format!(
            "{} ({})",
            describe(self.symbol(at)),
            self.units[at.0].at.file
        )
    }

    fn select(&self, target: Target, listing: &[String], choices: &[String], report: &mut Report) {
        let listed: HashMap<&str, usize> = listing
            .iter()
            .enumerate()
            .map(|(i, n)| (n.as_str(), i))
            .collect();
        let mut found_listed = HashSet::new();
        let mut used = HashSet::new();
        let mut run = Vec::new();
        for (u, unit) in self.units.iter().enumerate() {
            for (i, s) in unit.items.symbols.iter().enumerate() {
                if !(s.test && s.ignored && s.owner.is_none()) {
                    continue;
                }
                let mut path = unit.at.module.clone();
                path.push(s.name.clone());
                let name = path.join("::");
                let position = listed.get(name.as_str()).copied();
                if position.is_some() {
                    found_listed.insert(name.clone());
                }
                let Reached {
                    changed_helpers: reached,
                    removed_items: gone,
                } = self.reached((u, i));
                used.extend(reached.iter().copied());
                let reason = match self.changed.get(&(u, i)) {
                    Some(own) => own.to_string(),
                    None if reached.is_empty() && gone.is_empty() => {
                        if choices.is_empty() {
                            continue;
                        }
                        let choice =
                            syn::parse_str::<syn::ItemFn>(&s.tokens)
                                .ok()
                                .and_then(|test| {
                                    matching_choice(test.block.to_token_stream(), choices)
                                });
                        let Some(choice) = choice else { continue };
                        format!("quotes choice `{choice}`")
                    }
                    None => {
                        let mut items: Vec<String> =
                            reached.iter().map(|&h| self.describe(h)).collect();
                        items.extend(gone.iter().map(|&r| self.removed[r].description.clone()));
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
        let mut changed: Vec<At> = self.changed.keys().copied().collect();
        changed.sort();
        for at in changed {
            let s = self.symbol(at);
            if s.test {
                continue;
            }
            if self.units[at.0].root {
                harness.insert(self.units[at.0].at.file.clone());
            }
            if s.traited {
                report.uncertain.push(format!(
                    "changed {}: the compiler can call a trait's item where no code names it, so \
                     regressions that reach it only that way are not listed",
                    self.describe(at)
                ));
            } else if !used.contains(&at) {
                report.uncertain.push(format!(
                    "changed {}: no regression's code names it, so the regressions it affects, \
                     if any, are not listed",
                    self.describe(at)
                ));
            }
        }
        for removed in &self.removed {
            if removed.root {
                harness.insert(removed.file.clone());
            }
            if removed.traited {
                report.uncertain.push(format!(
                    "{}: the compiler could call a trait's item where no code names it, so \
                     regressions that reached it only that way are not listed",
                    removed.description
                ));
            }
        }
        report.harness.extend(harness);
    }
}

fn describe(s: &Symbol) -> String {
    match &s.owner {
        Some(Owner::Use) => format!("import `{}`", s.name),
        Some(Owner::Impl(owner)) => format!("`{}` in `{owner}`", s.name),
        None => format!("`{}`", s.name),
    }
}

/// Reads the current files from the working tree and the base through `git show`.
pub struct Git<'a> {
    pub root: &'a Path,
    pub revision: &'a str,
}

impl Git<'_> {
    fn git(&self) -> std::process::Command {
        let mut command = std::process::Command::new("git");
        command.arg("-C").arg(self.root);
        command
    }

    /// Whether the base revision has the path.
    fn in_base(&self, path: &str) -> Result<bool> {
        let output = self
            .git()
            .args([
                "--literal-pathspecs",
                "ls-tree",
                "--full-tree",
                "-z",
                self.revision,
                "--",
                path,
            ])
            .output()
            .context("running git ls-tree")?;
        if !output.status.success() {
            bail!(
                "git ls-tree {} -- {path} failed: {}",
                self.revision,
                String::from_utf8_lossy(&output.stderr).trim_end()
            );
        }
        Ok(!output.stdout.is_empty())
    }
}

impl Sources for Git<'_> {
    fn current(&self, path: &str) -> Result<Option<String>> {
        match std::fs::read_to_string(self.root.join(path)) {
            Ok(text) => Ok(Some(text)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e).with_context(|| format!("reading {path}")),
        }
    }

    fn base(&self, path: &str) -> Result<Option<String>> {
        if !self.in_base(path)? {
            return Ok(None);
        }
        let object = format!("{}:{path}", self.revision);
        let output = self
            .git()
            .args(["show", &object])
            .output()
            .context("running git show")?;
        if !output.status.success() {
            bail!(
                "git show {object} failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        Ok(Some(
            String::from_utf8(output.stdout).with_context(|| format!("{object} is not UTF-8"))?,
        ))
    }

    fn present(&self, path: &str) -> Result<bool> {
        // `symlink_metadata` keeps a symlink whose target is missing present.
        match std::fs::symlink_metadata(self.root.join(path)) {
            // A directory now where the file was means the file is gone.
            Ok(metadata) => Ok(!metadata.is_dir()),
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                ) =>
            {
                Ok(false)
            }
            Err(e) => Err(e).with_context(|| format!("checking whether {path} exists")),
        }
    }

    fn differs(&self, path: &str) -> Result<bool> {
        if !self.in_base(path)? {
            // `git diff` does not see a file the base lacks, such as an untracked one.
            return self.present(path);
        }
        let status = self
            .git()
            .args(["diff", "--quiet", "--no-renames", self.revision, "--", path])
            .status()
            .context("running git diff")?;
        match status.code() {
            Some(0) => Ok(false),
            Some(1) => Ok(true),
            _ => bail!("git diff {} -- {path} failed", self.revision),
        }
    }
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
