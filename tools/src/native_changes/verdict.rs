//! Whether a change is native-changing (#384): whether it changes what the game app or
//! `tests/native.rs` builds, runs or reads (docs/agents/native-tests.md, "Tickets and
//! deliveries").
//!
//! The changed paths come from `scripts/native`, which passes only the suite's inputs: the
//! paths its fingerprint excludes (Markdown, `docs`, `.claude`, `.github`, `scripts/check`,
//! `tools/src` and the others it names) are taken as what the app and harness never build or
//! read, so they never reach this, and the verdict follows them (#392). `tools/src` holds the
//! sources of `cuba-dev`, the crate of development commands this tool belongs to, which the
//! native harness neither builds nor runs (#575,
//! docs/adr/0005-development-commands-live-in-their-own-crate.md). A changed file that game or harness
//! code includes but the inputs leave out, such as `docs/player-instructions.md`, gets a note
//! and leaves the verdict alone: in game code only `cuba-tools player-folders` reads that file,
//! and the native suite never runs that command (docs/agents/native-tests.md gives the
//! evidence). A change that adds or alters an include in game or harness code is itself
//! native-changing.
//! Each path that does arrive is classified:
//!
//! - in the module tree of `tests/native.rs` (the harness): native-changing;
//! - in the module tree of the library or of a binary counted as game code (`cuba-libre`;
//!   `cuba-player`, which the harness runs; and `cuba-tools`, whose `seat` and `seat-wait`
//!   commands it runs, every module of it included): native-changing when an item outside `#[cfg(test)]` code is new,
//!   changed or removed, or anything outside named items changed. Only an exact `#[cfg(test)]`
//!   marks test code, on an item, an `impl` item or a module (whose whole tree is then test
//!   code); `cfg(any(test, …))` does not. Items are compared by their tokens, so plain comments
//!   and layout do not count, but doc comments (`///`, `//!`) and a `#[cfg(test)]` statement
//!   inside a game function do;
//! - only in `#[cfg(test)]` modules of those trees or in the integration tests: not
//!   native-changing;
//! - named by a literal `include_str!`, `include_bytes!` or `include!` path in game code or in
//!   the harness, attributes included: native-changing;
//! - anything else, a deleted path included: what this cannot tell. A file that game or
//!   harness code includes by a path that is not a literal is also reported under "cannot
//!   tell", since neither its name nor whether it changed is known.
//!
//! Every module of the library counts, whether or not the app calls it: the app builds the
//! whole library.
use super::{APP_ROOT, LIBRARY_ROOT, Sources, describe};
use anyhow::Result;
use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use unfolded_dev_tools::source_analysis::{
    ItemDiff, LoadedModule, Module, ModuleTree, non_test_items,
};

/// The binaries counted as game code, every module of each: the app, the player client the
/// native harness runs, and `cuba-tools`, whose `seat` and `seat-wait` commands it runs.
const APP_BINARIES: [&str; 3] = [
    "src/bin/cuba-libre.rs",
    "src/bin/cuba-player.rs",
    "src/bin/cuba-tools.rs",
];
/// How the verdict names the code an included file belongs to.
const BUILT: &str = "the app or the native harness builds";
/// The crate roots that neither the app nor the native harness builds.
const OTHER_ROOTS: [&str; 1] = ["tests/integration/main.rs"];

/// The verdict and what it rests on.
#[derive(Debug, Default)]
pub struct Verdict {
    /// What makes the change native-changing: changed items and files the app or the native
    /// harness builds or reads.
    pub native: Vec<String>,
    /// Changed paths this cannot classify, each with the reason.
    pub unclassified: Vec<String>,
    /// Advisory details, including possible stale Rustdoc and changed files that the app or
    /// harness includes outside the suite inputs.
    pub notes: Vec<String>,
}

/// The three verdicts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    NativeChanging,
    CannotTell,
    NotNativeChanging,
}

impl Verdict {
    /// Native-changing wins over cannot tell, which wins over not native-changing.
    pub fn kind(&self) -> Kind {
        if !self.native.is_empty() {
            Kind::NativeChanging
        } else if !self.unclassified.is_empty() {
            Kind::CannotTell
        } else {
            Kind::NotNativeChanging
        }
    }
}

/// What builds a file. A file reached several ways takes the highest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Class {
    /// A crate neither the app nor the harness builds.
    Other,
    /// Inside a `#[cfg(test)]` module of a game crate.
    Test,
    /// Game code: the library or an app binary.
    Game,
    /// The native harness.
    Harness,
}

struct Trees<'a> {
    tree: ModuleTree<'a>,
    class: HashMap<String, Class>,
    /// Every game module, a file or an inline module inside one.
    game: Vec<Module>,
    /// Game files whose current text does not parse.
    unparsed: BTreeSet<String>,
    /// Each file game or harness code includes by a literal path, with a file that includes it.
    included: BTreeMap<String, String>,
    /// Game and harness files that include a file by a path that is not a literal.
    opaque: BTreeSet<String>,
    /// Each module visited, with the highest class it was visited in.
    visited: HashMap<(String, Vec<String>), Class>,
}

impl Trees<'_> {
    fn visit(&mut self, at: &Module, class: Class) -> Result<()> {
        // A module reached again in a higher class, such as a library test module that an app
        // binary also declares as game code, is walked again in that class.
        let key = (at.file().to_string(), at.inline().to_vec());
        if self.visited.get(&key).is_some_and(|&seen| seen >= class) {
            return Ok(());
        }
        self.visited.insert(key, class);
        let items = match self.tree.load_module(at)? {
            LoadedModule::Missing => return Ok(()),
            LoadedModule::Unparsed => {
                let entry = self.class.entry(at.file().to_string()).or_insert(class);
                *entry = (*entry).max(class);
                if class == Class::Game {
                    self.unparsed.insert(at.file().to_string());
                }
                return Ok(());
            }
            LoadedModule::Loaded(items) => {
                let entry = self.class.entry(at.file().to_string()).or_insert(class);
                *entry = (*entry).max(class);
                items
            }
        };
        if matches!(class, Class::Game | Class::Harness) {
            if class == Class::Game {
                self.game.push(at.clone());
            }
            // Game code without its `#[cfg(test)]` parts; all of the harness. A `mod` item's
            // own attributes belong here, its content to the child module.
            let stripped;
            let kept: &[syn::Item] = if class == Class::Game {
                stripped = non_test_items(items);
                &stripped
            } else {
                items
            };
            let mut streams: Vec<TokenStream> = kept
                .iter()
                .map(|item| match item {
                    syn::Item::Mod(m) => m.attrs.iter().map(ToTokens::to_token_stream).collect(),
                    other => other.to_token_stream(),
                })
                .collect();
            if at.is_file_root()
                && let Some(file) = self.tree.parsed_file(at.file())
            {
                streams.extend(file.attrs.iter().map(ToTokens::to_token_stream));
            }
            let (mut found, mut opaque) = (Vec::new(), false);
            for stream in streams {
                includes(stream, &mut found, &mut opaque);
            }
            if opaque {
                self.opaque.insert(at.file().to_string());
            }
            for path in found {
                self.included
                    .entry(at.resolve_file_relative(&path))
                    .or_insert_with(|| at.file().to_string());
            }
        }
        for declared in self.tree.children(at)? {
            let child_class = if class != Class::Game {
                class
            } else if declared.cfg_test {
                Class::Test
            } else {
                class
            };
            if let Some(child) = declared.module {
                self.visit(&child, child_class)?;
            }
        }
        Ok(())
    }
}

/// The changed game items of one module, described.
fn compare(tree: &mut ModuleTree<'_>, at: &Module, verdict: &mut Verdict) -> Result<()> {
    let place = if at.path().is_empty() {
        format!("the crate root ({})", at.file())
    } else {
        format!("module `{}` ({})", at.display_path(), at.file())
    };
    let diff = tree.diff_non_test(at)?;
    if let (Some(now_items), Some(was_items)) = (tree.cached_items(at), tree.cached_base_items(at))
    {
        note_reattached_rustdoc(was_items, now_items, &place, &mut verdict.notes);
    }
    let out = &mut verdict.native;
    for change in &diff.items {
        let (verb, item) = match change {
            ItemDiff::Added(item) => ("new", item),
            ItemDiff::Changed(item) => ("changed", item),
            ItemDiff::Removed(item) => ("removed", item),
        };
        out.push(format!("{verb} {} in {place}", describe(item)));
    }
    if diff.rest_changed {
        out.push(format!(
            "{place} changed outside its named items (an item-level macro call, a glob \
             import or similar)"
        ));
    }
    if diff.declarations_changed {
        out.push(format!("a module declaration changed in {place}"));
    }
    if diff.inner_attrs_changed {
        out.push(format!("the inner attributes of {} changed", at.file()));
    }
    Ok(())
}

/// A deleted method's outer Rustdoc can attach to the next method. Look for an otherwise
/// identical successor with exactly those attributes prepended.
fn note_reattached_rustdoc(
    was: &[syn::Item],
    now: &[syn::Item],
    place: &str,
    notes: &mut Vec<String>,
) {
    let mut after: HashMap<(String, String), Vec<String>> = HashMap::new();
    for item in non_test_items(now) {
        let syn::Item::Impl(block) = item else {
            continue;
        };
        let header = impl_header(&block);
        let owner = impl_owner(&block);
        for inner in &block.items {
            let ident = match inner {
                syn::ImplItem::Fn(f) => &f.sig.ident,
                syn::ImplItem::Const(c) => &c.ident,
                syn::ImplItem::Type(t) => &t.ident,
                _ => continue,
            };
            after
                .entry((owner.clone(), ident.to_string()))
                .or_default()
                .push(format!("{header} {}", inner.to_token_stream()));
        }
    }
    for item in was {
        let syn::Item::Impl(block) = item else {
            continue;
        };
        if is_cfg_test(&block.attrs) {
            continue;
        }
        let owner_name = impl_owner(block);
        for pair in block.items.windows(2) {
            let [syn::ImplItem::Fn(removed), syn::ImplItem::Fn(next)] = pair else {
                continue;
            };
            let removed_name = removed.sig.ident.to_string();
            let next_name = next.sig.ident.to_string();
            if is_cfg_test(&removed.attrs)
                || after.contains_key(&(owner_name.clone(), removed_name.clone()))
            {
                continue;
            }
            let Some([actual]) = after
                .get(&(owner_name.clone(), next_name.clone()))
                .map(Vec::as_slice)
            else {
                continue;
            };
            let mut docs = removed
                .attrs
                .iter()
                .filter(|attr| {
                    matches!(attr.style, syn::AttrStyle::Outer)
                        && matches!(&attr.meta, syn::Meta::NameValue(attr) if attr.path.is_ident("doc"))
                })
                .peekable();
            if docs.peek().is_none() {
                continue;
            }
            let mut expected = next.clone();
            expected.attrs.splice(..0, docs.cloned());
            let header = impl_header(block);
            if *actual == format!("{header} {}", expected.to_token_stream()) {
                notes.push(format!(
                    "possible stale Rustdoc on `{next_name}` in `{owner_name}` in {place} \
                     matches the removed neighboring method `{removed_name}`"
                ));
            }
        }
    }
}

fn is_cfg_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("cfg")
            && matches!(&a.meta, syn::Meta::List(list) if list.tokens.to_string() == "test")
    })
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

/// Classifies each changed path.
pub fn judge(sources: &dyn Sources, changed: &BTreeSet<&str>) -> Result<Verdict> {
    let mut trees = Trees {
        tree: ModuleTree::new(sources),
        class: HashMap::new(),
        game: Vec::new(),
        unparsed: BTreeSet::new(),
        included: BTreeMap::new(),
        opaque: BTreeSet::new(),
        visited: HashMap::new(),
    };
    let roots = [(APP_ROOT, Class::Harness), (LIBRARY_ROOT, Class::Game)]
        .into_iter()
        .chain(APP_BINARIES.map(|r| (r, Class::Game)))
        .chain(OTHER_ROOTS.map(|r| (r, Class::Other)));
    for (root, class) in roots {
        trees.visit(&Module::root(root), class)?;
    }
    let mut verdict = Verdict::default();
    for &path in changed {
        if let Some(by) = trees.included.get(path) {
            verdict
                .native
                .push(format!("{path}: included by {by}, which {BUILT}"));
            continue;
        }
        match trees.class.get(path) {
            Some(Class::Harness) => verdict.native.push(format!(
                "{path}: part of the native harness (tests/native.rs and its modules)"
            )),
            Some(Class::Game) if trees.unparsed.contains(path) => verdict
                .native
                .push(format!("{path}: game code this tool cannot parse")),
            Some(Class::Game) => {
                for at in trees.game.iter().filter(|at| at.file() == path) {
                    compare(&mut trees.tree, at, &mut verdict)?;
                }
            }
            Some(Class::Test | Class::Other) => {}
            None if !sources.present(path)? => verdict.unclassified.push(format!(
                "{path}: deleted, so what built or read it is not known"
            )),
            None => verdict.unclassified.push(format!(
                "{path}: neither a module of a crate this tool knows nor a file that game or \
                 harness code includes by a literal path"
            )),
        }
    }
    // The verdict follows the suite inputs (#392): a file game or harness code includes but
    // the inputs leave out, such as `docs/player-instructions.md`, never arrives as a changed
    // path. Name it in a note when it differs, so that a reader can add it to the inputs if the
    // native suite does read it.
    for (path, by) in &trees.included {
        if !changed.contains(path.as_str()) && sources.differs(path)? {
            verdict.notes.push(format!(
                "{path}: included by {by}, which {BUILT}, but the suite inputs leave it out; if \
                 the native suite reads it, add it to them (the `among` pathspec in \
                 scripts/native)"
            ));
        }
    }
    // Which file a non-literal include reads is not known, nor whether it changed.
    for file in &trees.opaque {
        verdict.unclassified.push(format!(
            "{file} includes a file by a path that is not a literal, so whether that file \
             changed is not known"
        ));
    }
    Ok(verdict)
}

/// The literal paths of `include_str!`, `include_bytes!` and `include!` calls in the tokens.
/// `opaque` is set when such a call's path is not one string literal.
fn includes(tokens: TokenStream, found: &mut Vec<String>, opaque: &mut bool) {
    let trees: Vec<TokenTree> = tokens.into_iter().collect();
    for (i, tree) in trees.iter().enumerate() {
        match tree {
            TokenTree::Ident(name)
                if matches!(
                    name.to_string().as_str(),
                    "include_str" | "include_bytes" | "include"
                ) =>
            {
                if let (Some(TokenTree::Punct(bang)), Some(TokenTree::Group(arguments))) =
                    (trees.get(i + 1), trees.get(i + 2))
                    && bang.as_char() == '!'
                {
                    match literal_path(arguments.stream()) {
                        Some(path) => found.push(path),
                        None => *opaque = true,
                    }
                }
            }
            TokenTree::Group(g) => includes(g.stream(), found, opaque),
            _ => {}
        }
    }
}

/// The string when the arguments are one string literal, with an optional trailing comma.
fn literal_path(arguments: TokenStream) -> Option<String> {
    let mut tokens = arguments.into_iter();
    let TokenTree::Literal(literal) = tokens.next()? else {
        return None;
    };
    match tokens.next() {
        None => {}
        Some(TokenTree::Punct(p)) if p.as_char() == ',' && tokens.next().is_none() => {}
        Some(_) => return None,
    }
    syn::parse_str::<syn::LitStr>(&literal.to_string())
        .ok()
        .map(|s| s.value())
}
