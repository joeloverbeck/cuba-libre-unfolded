//! Which native regressions changed since a revision (#369), for `scripts/native --changed-since`.
//!
//! A regression is listed when its own item changed, when it is new, or when its code names a
//! changed item of the native test sources (a helper), directly or through other test items.
//! Names resolve the way the compiler would let them, but by name only: a regression that names
//! a helper of the same name elsewhere is listed too, which can only add regressions. Changes to
//! game code are reported as paths and reach no regression here.
//!
//! The native test sources are the app's test crate (`tests/native.rs` and every module it
//! declares, `cfg`-gated ones included) and, in the library, each `#[cfg(test)]` module on the
//! path of a listed library regression, with its submodules.
use anyhow::{Context, Result, bail};
use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
use quote::ToTokens;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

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
}

/// The test binary a regression runs in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Target {
    App,
    Library,
}

impl Target {
    pub fn label(self) -> &'static str {
        match self {
            Target::App => "app",
            Target::Library => "library",
        }
    }
}

/// A listed regression to run, and why.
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
    /// Harness files with a changed item other than a regression.
    pub harness: Vec<String>,
    /// Changed paths outside the native test sources.
    pub other: Vec<String>,
}

/// Finds the changed regressions. `changed` holds the repository-relative paths that differ
/// from the base; `app` and `library` are the runner's listings of each test binary.
pub fn analyse(
    sources: &dyn Sources,
    changed: &[String],
    app: &[String],
    library: &[String],
) -> Result<Report> {
    let changed: BTreeSet<&str> = changed.iter().map(String::as_str).collect();
    let mut report = Report::default();
    let mut crates = Vec::new();
    for (target, root, listing) in [
        (Target::App, APP_ROOT, app),
        (Target::Library, LIBRARY_ROOT, library),
    ] {
        let mut walk = Walk::new(sources, target);
        if target == Target::App {
            walk.unit(root, true, &[], &[], true)?;
        } else {
            let mut roots = BTreeSet::new();
            for name in listing {
                match walk.scope_root(root, name)? {
                    Some(scope) => {
                        roots.insert(scope);
                    }
                    None => report.uncertain.push(format!(
                        "listed library regression `{name}` is not inside a `#[cfg(test)]` module \
                         this tool can read; it is not listed"
                    )),
                }
            }
            for scope in roots {
                walk.unit(
                    &scope.file,
                    scope.mod_rs,
                    &scope.inline,
                    &scope.module,
                    true,
                )?;
            }
        }
        crates.push((target, walk, listing));
    }
    let mut test_files = BTreeSet::new();
    for (target, walk, listing) in &crates {
        let graph = Graph::new(&walk.units, &changed, sources, &mut report)?;
        test_files.extend(
            walk.units
                .iter()
                .filter(|u| u.inline.is_empty())
                .map(|u| u.file.clone()),
        );
        graph.select(*target, listing, &mut report);
        // A file holding a `#[cfg(test)]` module may also hold game code.
        if *target == Target::Library {
            for (file, mods) in &walk.scoped_inline {
                if changed.contains(file.as_str())
                    && outside_text(sources.current(file)?, mods)?
                        != outside_text(sources.base(file)?, mods)?
                {
                    report.other.push(file.clone());
                }
            }
        }
    }
    let scoped: BTreeSet<&String> = crates
        .iter()
        .flat_map(|(_, walk, _)| walk.scoped_inline.keys())
        .collect();
    for path in changed {
        if !test_files.contains(path) && !scoped.contains(&path.to_string()) {
            report.other.push(path.to_string());
        }
    }
    report.other.sort();
    report.other.dedup();
    Ok(report)
}

/// One module's items: a whole file, or an inline `mod` block inside one.
struct Unit {
    file: String,
    /// The inline `mod` names from the file's top level to this module.
    inline: Vec<String>,
    /// The module's path in its crate.
    module: Vec<String>,
    /// Whether this module roots the walked scope (the harness).
    root: bool,
    symbols: Vec<Symbol>,
    /// Token text of items that are neither named nor `use`, such as item-level macro calls.
    rest: String,
}

struct Symbol {
    name: String,
    /// The `impl` header for a method or associated item.
    owner: Option<String>,
    kind: Kind,
    tokens: String,
    /// Visible outside its module's subtree.
    public: bool,
    test: bool,
    ignored: bool,
    /// Every identifier in the item, and those used like a call (followed by `(`, `::`, `!`,
    /// `,` or the end of a group).
    names: HashSet<String>,
    calls: HashSet<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Callable,
    Other,
}

struct ScopeRoot {
    file: String,
    mod_rs: bool,
    inline: Vec<String>,
    module: Vec<String>,
}

impl PartialEq for ScopeRoot {
    fn eq(&self, other: &Self) -> bool {
        self.module == other.module
    }
}
impl Eq for ScopeRoot {}
impl PartialOrd for ScopeRoot {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for ScopeRoot {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.module.cmp(&other.module)
    }
}

struct Walk<'a> {
    sources: &'a dyn Sources,
    target: Target,
    parsed: HashMap<String, syn::File>,
    units: Vec<Unit>,
    /// Files whose `#[cfg(test)]` inline modules root a library scope, with those modules.
    scoped_inline: BTreeMap<String, Vec<Vec<String>>>,
}

impl<'a> Walk<'a> {
    fn new(sources: &'a dyn Sources, target: Target) -> Self {
        Walk {
            sources,
            target,
            parsed: HashMap::new(),
            units: Vec::new(),
            scoped_inline: BTreeMap::new(),
        }
    }

    fn file(&mut self, path: &str) -> Result<Option<&syn::File>> {
        if !self.parsed.contains_key(path) {
            let Some(text) = self.sources.current(path)? else {
                return Ok(None);
            };
            let file = syn::parse_file(&text).with_context(|| format!("parsing {path}"))?;
            self.parsed.insert(path.to_string(), file);
        }
        Ok(self.parsed.get(path))
    }

    /// The items of the module at `inline` inside `file`.
    fn items(&mut self, file: &str, inline: &[String]) -> Result<Vec<syn::Item>> {
        let Some(parsed) = self.file(file)? else {
            bail!("{file} is declared as a module but does not exist");
        };
        inline_items(&parsed.items, inline)
            .with_context(|| format!("{file} has no inline module {}", inline.join("::")))
    }

    /// Follows a listed library name's modules to the first `#[cfg(test)]` one.
    fn scope_root(&mut self, root: &str, name: &str) -> Result<Option<ScopeRoot>> {
        let segments: Vec<&str> = name.split("::").collect();
        let (mut file, mut mod_rs, mut inline, mut module) = (
            root.to_string(),
            true,
            Vec::<String>::new(),
            Vec::<String>::new(),
        );
        for segment in &segments[..segments.len() - 1] {
            let items = self.items(&file, &inline)?;
            let Some(declared) = items.iter().find_map(|item| match item {
                syn::Item::Mod(m) if m.ident == segment => Some(m.clone()),
                _ => None,
            }) else {
                return Ok(None);
            };
            module.push(segment.to_string());
            if declared.content.is_some() {
                inline.push(segment.to_string());
            } else {
                let Some((child, child_mod_rs)) =
                    self.child_file(&file, mod_rs, &inline, &declared)?
                else {
                    return Ok(None);
                };
                (file, mod_rs, inline) = (child, child_mod_rs, Vec::new());
            }
            if is_cfg_test(&declared.attrs) {
                if !inline.is_empty() {
                    self.scoped_inline
                        .entry(file.clone())
                        .or_default()
                        .push(inline.clone());
                }
                return Ok(Some(ScopeRoot {
                    file,
                    mod_rs,
                    inline,
                    module,
                }));
            }
        }
        Ok(None)
    }

    /// The file a `mod name;` declaration loads, and whether it is a `mod.rs`-like file.
    fn child_file(
        &mut self,
        file: &str,
        mod_rs: bool,
        inline: &[String],
        declared: &syn::ItemMod,
    ) -> Result<Option<(String, bool)>> {
        let parent = Path::new(file).parent().unwrap_or(Path::new(""));
        let mut directory = if mod_rs {
            parent.to_path_buf()
        } else {
            let stem = Path::new(file).file_stem().unwrap_or_default();
            parent.join(stem)
        };
        if let Some(path) = path_attribute(&declared.attrs) {
            let base = if inline.is_empty() {
                parent.to_path_buf()
            } else {
                inline.iter().fold(directory, |d, m| d.join(m))
            };
            return Ok(Some((slash(&base.join(path)), true)));
        }
        for m in inline {
            directory = directory.join(m);
        }
        let name = declared.ident.to_string();
        let flat = slash(&directory.join(format!("{name}.rs")));
        if self.sources.current(&flat)?.is_some() {
            return Ok(Some((flat, false)));
        }
        let nested = slash(&directory.join(&name).join("mod.rs"));
        if self.sources.current(&nested)?.is_some() {
            return Ok(Some((nested, true)));
        }
        Ok(None)
    }

    /// Collects a module and every module below it.
    fn unit(
        &mut self,
        file: &str,
        mod_rs: bool,
        inline: &[String],
        module: &[String],
        root: bool,
    ) -> Result<()> {
        let items = self.items(file, inline)?;
        let (symbols, rest) = symbols(&items);
        self.units.push(Unit {
            file: file.to_string(),
            inline: inline.to_vec(),
            module: module.to_vec(),
            root,
            symbols,
            rest,
        });
        for item in &items {
            let syn::Item::Mod(declared) = item else {
                continue;
            };
            let mut child_module = module.to_vec();
            child_module.push(declared.ident.to_string());
            if declared.content.is_some() {
                let mut child_inline = inline.to_vec();
                child_inline.push(declared.ident.to_string());
                self.unit(file, mod_rs, &child_inline, &child_module, false)?;
            } else if let Some((child, child_mod_rs)) =
                self.child_file(file, mod_rs, inline, declared)?
            {
                self.unit(&child, child_mod_rs, &[], &child_module, false)?;
            } else {
                bail!(
                    "{}: cannot find the file of module `{}` declared in {file}",
                    self.target.label(),
                    child_module.join("::")
                );
            }
        }
        Ok(())
    }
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

/// The named items of a module, and the token text of its other items except `use` and `mod`.
fn symbols(items: &[syn::Item]) -> (Vec<Symbol>, String) {
    let mut out = Vec::new();
    let mut rest = String::new();
    let public = |v: &syn::Visibility| !matches!(v, syn::Visibility::Inherited);
    for item in items {
        let tokens = item.to_token_stream();
        let named: Option<(&syn::Ident, Kind, bool, &[syn::Attribute])> = match item {
            syn::Item::Fn(f) => Some((&f.sig.ident, Kind::Callable, public(&f.vis), &f.attrs)),
            syn::Item::Const(c) => Some((&c.ident, Kind::Other, public(&c.vis), &[])),
            syn::Item::Static(s) => Some((&s.ident, Kind::Other, public(&s.vis), &[])),
            syn::Item::Struct(s) => Some((&s.ident, Kind::Other, public(&s.vis), &[])),
            syn::Item::Enum(e) => Some((&e.ident, Kind::Other, public(&e.vis), &[])),
            syn::Item::Union(u) => Some((&u.ident, Kind::Other, public(&u.vis), &[])),
            syn::Item::Type(t) => Some((&t.ident, Kind::Other, public(&t.vis), &[])),
            syn::Item::Trait(t) => Some((&t.ident, Kind::Other, public(&t.vis), &[])),
            // `macro_rules!` is in scope textually after its definition: treat it as public.
            syn::Item::Macro(syn::ItemMacro {
                ident: Some(ident), ..
            }) => Some((ident, Kind::Callable, true, &[])),
            _ => None,
        };
        if let Some((ident, kind, public, attrs)) = named {
            out.push(symbol(
                ident.to_string(),
                None,
                kind,
                &tokens,
                public,
                attrs,
            ));
            continue;
        }
        match item {
            syn::Item::Impl(i) => {
                let mut header = i.clone();
                header.items.clear();
                let header = header.to_token_stream().to_string();
                let owner = match &i.trait_ {
                    Some((_, path, _)) => format!(
                        "impl {} for {}",
                        path.to_token_stream(),
                        i.self_ty.to_token_stream()
                    ),
                    None => format!("impl {}", i.self_ty.to_token_stream()),
                };
                let traited = i.trait_.is_some();
                for inner in &i.items {
                    let (name, kind, vis) = match inner {
                        syn::ImplItem::Fn(f) => (f.sig.ident.to_string(), Kind::Callable, &f.vis),
                        syn::ImplItem::Const(c) => (c.ident.to_string(), Kind::Other, &c.vis),
                        syn::ImplItem::Type(t) => (t.ident.to_string(), Kind::Other, &t.vis),
                        _ => {
                            rest.push_str(&inner.to_token_stream().to_string());
                            continue;
                        }
                    };
                    let tokens = inner.to_token_stream();
                    let mut s = symbol(
                        name,
                        Some(owner.clone()),
                        kind,
                        &tokens,
                        traited || public(vis),
                        &[],
                    );
                    // A changed header changes every item under it.
                    s.tokens = format!("{header} {}", s.tokens);
                    out.push(s);
                }
            }
            syn::Item::Use(_) | syn::Item::Mod(_) => {}
            _ => rest.push_str(&tokens.to_string()),
        }
    }
    (out, rest)
}

fn symbol(
    name: String,
    owner: Option<String>,
    kind: Kind,
    tokens: &TokenStream,
    public: bool,
    attrs: &[syn::Attribute],
) -> Symbol {
    let mut names = HashSet::new();
    let mut calls = HashSet::new();
    identifiers(tokens.clone(), &mut names, &mut calls);
    Symbol {
        name,
        owner,
        kind,
        tokens: tokens.to_string(),
        public,
        test: has_attribute(attrs, "test"),
        ignored: has_attribute(attrs, "ignore"),
        names,
        calls,
    }
}

fn identifiers(tokens: TokenStream, names: &mut HashSet<String>, calls: &mut HashSet<String>) {
    let trees: Vec<TokenTree> = tokens.into_iter().collect();
    for (i, tree) in trees.iter().enumerate() {
        match tree {
            TokenTree::Ident(ident) => {
                let name = ident.to_string();
                let call = match trees.get(i + 1) {
                    None => true,
                    Some(TokenTree::Group(g)) => g.delimiter() == Delimiter::Parenthesis,
                    Some(TokenTree::Punct(p)) => {
                        p.as_char() == '!'
                            || p.as_char() == ','
                            || (p.as_char() == ':'
                                && p.spacing() == Spacing::Joint
                                && matches!(trees.get(i + 2), Some(TokenTree::Punct(q)) if q.as_char() == ':'))
                    }
                    _ => false,
                };
                if call {
                    calls.insert(name.clone());
                }
                names.insert(name);
            }
            TokenTree::Group(g) => identifiers(g.stream(), names, calls),
            _ => {}
        }
    }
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

type Key = (Vec<String>, Option<String>, String);

struct Graph<'u> {
    units: &'u [Unit],
    /// Changed symbols by unit and symbol index, with "new" for an item the base lacks.
    changed: HashMap<(usize, usize), &'static str>,
    by_name: HashMap<&'u str, Vec<(usize, usize)>>,
}

impl<'u> Graph<'u> {
    fn new(
        units: &'u [Unit],
        changed_paths: &BTreeSet<&str>,
        sources: &dyn Sources,
        report: &mut Report,
    ) -> Result<Self> {
        let mut changed = HashMap::new();
        let mut bases: HashMap<&str, Option<syn::File>> = HashMap::new();
        for (u, unit) in units.iter().enumerate() {
            if !changed_paths.contains(unit.file.as_str()) {
                continue;
            }
            if !bases.contains_key(unit.file.as_str()) {
                let parsed = match sources.base(&unit.file)? {
                    // A base that does not parse counts as absent: every item is new.
                    Some(text) => syn::parse_file(&text).ok(),
                    None => None,
                };
                bases.insert(&unit.file, parsed);
            }
            let base_items = bases[unit.file.as_str()]
                .as_ref()
                .and_then(|f| inline_items(&f.items, &unit.inline))
                .unwrap_or_default();
            let (base_symbols, base_rest) = symbols(&base_items);
            let base: HashMap<Key, &str> = base_symbols
                .iter()
                .map(|s| {
                    (
                        (unit.module.clone(), s.owner.clone(), s.name.clone()),
                        s.tokens.as_str(),
                    )
                })
                .collect();
            for (i, s) in unit.symbols.iter().enumerate() {
                match base.get(&(unit.module.clone(), s.owner.clone(), s.name.clone())) {
                    None => {
                        changed.insert((u, i), "new");
                    }
                    Some(tokens) if *tokens != s.tokens => {
                        changed.insert((u, i), "body changed");
                    }
                    Some(_) => {}
                }
            }
            if base_rest != unit.rest {
                report.uncertain.push(format!(
                    "{}: module `{}` changed outside its named items (an item-level macro call or \
                     similar); the regressions it affects are not listed",
                    unit.file,
                    display_module(&unit.module)
                ));
            }
        }
        let mut by_name: HashMap<&str, Vec<(usize, usize)>> = HashMap::new();
        for (u, unit) in units.iter().enumerate() {
            for (i, s) in unit.symbols.iter().enumerate() {
                by_name.entry(&s.name).or_default().push((u, i));
            }
        }
        Ok(Graph {
            units,
            changed,
            by_name,
        })
    }

    fn symbol(&self, at: (usize, usize)) -> &Symbol {
        &self.units[at.0].symbols[at.1]
    }

    /// Symbols `from` names that are visible from its module.
    fn references(&self, from: (usize, usize)) -> Vec<(usize, usize)> {
        let caller = self.symbol(from);
        let module = &self.units[from.0].module;
        let mut out = Vec::new();
        for name in &caller.names {
            for &to in self.by_name.get(name.as_str()).into_iter().flatten() {
                let target = self.symbol(to);
                let used = match target.kind {
                    Kind::Callable => caller.calls.contains(name),
                    Kind::Other => true,
                };
                let visible = target.public || module.starts_with(&self.units[to.0].module);
                if to != from && used && visible {
                    out.push(to);
                }
            }
        }
        out
    }

    /// Changed non-regression symbols a symbol reaches.
    fn reached(&self, start: (usize, usize)) -> BTreeSet<(usize, usize)> {
        let mut seen = HashSet::from([start]);
        let mut stack = vec![start];
        let mut found = BTreeSet::new();
        while let Some(at) = stack.pop() {
            for to in self.references(at) {
                if seen.insert(to) {
                    if self.changed.contains_key(&to) && !self.symbol(to).test {
                        found.insert(to);
                    }
                    stack.push(to);
                }
            }
        }
        found
    }

    fn describe(&self, at: (usize, usize)) -> String {
        let s = self.symbol(at);
        let unit = &self.units[at.0];
        let item = match &s.owner {
            Some(owner) => format!("`{}` in `{owner}`", s.name),
            None => format!("`{}`", s.name),
        };
        format!("{item} ({})", unit.file)
    }

    fn select(&self, target: Target, listing: &[String], report: &mut Report) {
        let listed: HashMap<&str, usize> = listing
            .iter()
            .enumerate()
            .map(|(i, n)| (n.as_str(), i))
            .collect();
        let mut found_listed = HashSet::new();
        let mut used = HashSet::new();
        let mut run = Vec::new();
        for (u, unit) in self.units.iter().enumerate() {
            for (i, s) in unit.symbols.iter().enumerate() {
                if !(s.test && s.ignored && s.owner.is_none()) {
                    continue;
                }
                let mut path = unit.module.clone();
                path.push(s.name.clone());
                let name = path.join("::");
                let reached = self.reached((u, i));
                used.extend(reached.iter().copied());
                let reason = match self.changed.get(&(u, i)) {
                    Some(own) => Some(own.to_string()),
                    None if reached.is_empty() => None,
                    None => {
                        let mut helpers: Vec<String> =
                            reached.iter().map(|&h| self.describe(h)).collect();
                        let more = helpers.len().saturating_sub(3);
                        helpers.truncate(3);
                        let mut text = format!("reaches changed {}", helpers.join(", "));
                        if more > 0 {
                            text.push_str(&format!(" and {more} more"));
                        }
                        Some(text)
                    }
                };
                let position = listed.get(name.as_str()).copied();
                if position.is_some() {
                    found_listed.insert(name.clone());
                }
                let Some(reason) = reason else { continue };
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
                    "{}: listed regression `{name}` was not found in the sources this tool reads; \
                     it is not listed",
                    target.label()
                ));
            }
        }
        let mut harness = BTreeSet::new();
        let mut changed: Vec<_> = self.changed.keys().copied().collect();
        changed.sort();
        for at in changed {
            let s = self.symbol(at);
            if s.test {
                continue;
            }
            if self.units[at.0].root {
                harness.insert(self.units[at.0].file.clone());
            }
            if !used.contains(&at) {
                report.uncertain.push(format!(
                    "changed {}: no regression's code names it, so the regressions it affects, \
                     if any, are not listed",
                    self.describe(at)
                ));
            }
        }
        report.harness.extend(harness);
    }
}

fn display_module(module: &[String]) -> String {
    if module.is_empty() {
        "crate root".to_string()
    } else {
        module.join("::")
    }
}

/// Reads the current files from the working tree and the base through `git show`.
pub struct Git<'a> {
    pub root: &'a Path,
    pub revision: &'a str,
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
        let object = format!("{}:{path}", self.revision);
        let exists = std::process::Command::new("git")
            .arg("-C")
            .arg(self.root)
            .args(["cat-file", "-e", &object])
            .status()
            .context("running git cat-file")?;
        if !exists.success() {
            return Ok(None);
        }
        let output = std::process::Command::new("git")
            .arg("-C")
            .arg(self.root)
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
    for s in &report.run {
        out.push_str(&format!(
            "  {:<8} {}  ({})\n",
            s.target.label(),
            s.name,
            s.reason
        ));
    }
    if !report.unlisted.is_empty() {
        out.push_str(
            "changed but not in the runner's listing (run each with its catalogue command, \
             docs/agents/native-tests.md):\n",
        );
        for s in &report.unlisted {
            out.push_str(&format!(
                "  {:<8} {}  ({})\n",
                s.target.label(),
                s.name,
                s.reason
            ));
        }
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
             run the wider focused selectors and, for delivery, the complete suite:\n",
        );
        for path in &report.other {
            out.push_str(&format!("  {path}\n"));
        }
    }
    out
}

/// One `TARGET<TAB>NAME` line per regression to run.
pub fn names(report: &Report) -> String {
    report
        .run
        .iter()
        .map(|s| format!("{}\t{}\n", s.target.label(), s.name))
        .collect()
}

#[cfg(test)]
mod tests {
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
    }

    impl Sources for Memory {
        fn current(&self, path: &str) -> Result<Option<String>> {
            Ok(self.current.get(path).cloned())
        }
        fn base(&self, path: &str) -> Result<Option<String>> {
            Ok(self.base.get(path).cloned())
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
        #[test]
        #[ignore = "needs Vulkan"]
        fn regression_root() { let app = launch(); app.settle(); }
    "#;
    const RALLY: &str = r#"
        use super::*;
        fn pay(n: u8) -> u8 { n }
        #[test]
        #[ignore = "needs Vulkan"]
        fn regression_pays() { let app = launch(); pay(app.settle()); }
        #[test]
        #[ignore = "needs Vulkan"]
        fn regression_waits() { let app = launch(); }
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
            .both("tests/native/rally.rs", RALLY)
            .both("tests/native/review.rs", REVIEW)
            .both("src/lib.rs", LIB)
            .both("src/table/tests/twelve.rs", TWELVE)
    }

    fn app() -> Vec<String> {
        [
            "regression_root",
            "rally::regression_pays",
            "rally::regression_waits",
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

    fn selected(report: &Report) -> Vec<(&str, &str)> {
        report
            .run
            .iter()
            .map(|s| (s.target.label(), s.name.as_str()))
            .collect()
    }

    #[test]
    fn a_changed_body_lists_only_its_regression() {
        let changed = RALLY.replace("pay(app.settle()); }", "pay(app.settle()); pay(2); }");
        let s = sources()
            .both(APP_ROOT, HARNESS)
            .both("src/table.rs", TABLE)
            .now("tests/native/rally.rs", &changed);
        let report = run(&s, &["tests/native/rally.rs"]);
        assert_eq!(selected(&report), [("app", "rally::regression_pays")]);
        assert_eq!(report.run[0].reason, "body changed");
        assert!(
            report.uncertain.is_empty() && report.other.is_empty() && report.harness.is_empty()
        );
    }

    #[test]
    fn a_comment_or_layout_change_lists_nothing() {
        let changed = RALLY.replace(
            "fn pay(n: u8) -> u8 { n }",
            "// pays\nfn pay(n: u8)\n  -> u8 {\n n\n}",
        );
        let s = sources()
            .both(APP_ROOT, HARNESS)
            .both("src/table.rs", TABLE)
            .now("tests/native/rally.rs", &changed);
        assert!(run(&s, &["tests/native/rally.rs"]).run.is_empty());
    }

    #[test]
    fn a_changed_helper_lists_its_callers_through_other_helpers() {
        let changed = HARNESS.replace("{ 1 }", "{ 4 }");
        let s = sources()
            .now(APP_ROOT, &changed)
            .was(APP_ROOT, HARNESS)
            .both("src/table.rs", TABLE);
        let report = run(&s, &[APP_ROOT]);
        assert_eq!(
            selected(&report),
            [
                ("app", "regression_root"),
                ("app", "rally::regression_pays")
            ]
        );
        assert!(
            report.run[0]
                .reason
                .starts_with("reaches changed `settle` in `impl Native`")
        );
        assert_eq!(report.harness, [APP_ROOT]);
        // The gated module's regression does not call `settle`.
        assert!(report.unlisted.is_empty());
    }

    #[test]
    fn a_gated_regression_is_reported_as_unlisted() {
        let changed = HARNESS.replace(
            "fn launch() -> Native { Native }",
            "fn launch() -> Native { let n = Native; n }",
        );
        let s = sources()
            .now(APP_ROOT, &changed)
            .was(APP_ROOT, HARNESS)
            .both("src/table.rs", TABLE);
        let report = run(&s, &[APP_ROOT]);
        assert_eq!(report.run.len(), 3);
        assert_eq!(report.unlisted.len(), 1);
        assert_eq!(report.unlisted[0].name, "review::regression_reviews");
    }

    #[test]
    fn a_new_regression_is_listed_and_a_deleted_one_is_not() {
        let changed = RALLY.replace(
            "fn regression_waits() { let app = launch(); }",
            "fn regression_new() {}",
        );
        let s = sources()
            .both(APP_ROOT, HARNESS)
            .both("src/table.rs", TABLE)
            .now("tests/native/rally.rs", &changed);
        let listing = [
            "regression_root",
            "rally::regression_pays",
            "rally::regression_new",
        ]
        .map(String::from);
        let report = analyse(&s, &["tests/native/rally.rs".into()], &listing, &library()).unwrap();
        assert_eq!(selected(&report), [("app", "rally::regression_new")]);
        assert_eq!(report.run[0].reason, "new");
    }

    #[test]
    fn a_library_regression_is_listed_with_its_full_path() {
        let changed = TWELVE.replace("super::ask();", "super::ask(); super::ask();");
        let s = sources()
            .both(APP_ROOT, HARNESS)
            .both("src/table.rs", TABLE)
            .now("src/table/tests/twelve.rs", &changed);
        let report = run(&s, &["src/table/tests/twelve.rs"]);
        assert_eq!(
            selected(&report),
            [("library", "table::tests::twelve::regression_twelve")]
        );
        assert!(report.other.is_empty());
    }

    #[test]
    fn a_library_harness_change_lists_its_callers_and_game_code_is_only_reported() {
        let harness_changed = TABLE.replace("{ 3 }", "{ 5 }");
        let s = sources()
            .both(APP_ROOT, HARNESS)
            .now("src/table.rs", &harness_changed)
            .was("src/table.rs", TABLE);
        let report = run(&s, &["src/table.rs"]);
        assert_eq!(
            selected(&report),
            [("library", "table::tests::twelve::regression_twelve")]
        );
        assert_eq!(report.harness, ["src/table.rs"]);
        assert!(report.other.is_empty());

        let game_changed = TABLE.replace("{ 2 }", "{ 6 }");
        let s = sources()
            .both(APP_ROOT, HARNESS)
            .now("src/table.rs", &game_changed)
            .was("src/table.rs", TABLE)
            .now("art/layout.json", "{}");
        let report = run(&s, &["src/table.rs", "art/layout.json"]);
        assert!(report.run.is_empty());
        assert_eq!(report.other, ["art/layout.json", "src/table.rs"]);
    }

    #[test]
    fn a_helper_no_regression_names_is_reported() {
        let base = format!("{HARNESS}\nimpl Drop for Native {{ fn drop(&mut self) {{}} }}");
        let changed = base.replace("fn drop(&mut self) {}", "fn drop(&mut self) { let _ = 1; }");
        let s = sources()
            .now(APP_ROOT, &changed)
            .was(APP_ROOT, &base)
            .both("src/table.rs", TABLE);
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
    fn a_private_helper_reaches_only_its_own_module() {
        // `pay` in rally is private; a same-named private helper in review does not reach it.
        let review = REVIEW.replace(
            "super::launch(); }",
            "super::launch(); pay(); }\nfn pay() {}",
        );
        let changed = RALLY.replace("{ n }", "{ n + 1 }");
        let s = sources()
            .both(APP_ROOT, HARNESS)
            .both("src/table.rs", TABLE)
            .both("tests/native/review.rs", &review)
            .now("tests/native/rally.rs", &changed);
        let report = run(&s, &["tests/native/rally.rs"]);
        assert_eq!(selected(&report), [("app", "rally::regression_pays")]);
        assert!(report.unlisted.is_empty());
    }

    #[test]
    fn a_listed_name_the_sources_lack_is_reported() {
        let s = sources()
            .both(APP_ROOT, HARNESS)
            .both("src/table.rs", TABLE);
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
}
