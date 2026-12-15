//! Drift guard for `scripts/check`'s `check inputs` fingerprint (#611).
//!
//! Parses every Rust source file in `src/`, `tests/` and `tools/src/` and
//! verifies that every path read via `include_str!`, `include_bytes!`,
//! `include!`, `concat!(env!("CARGO_MANIFEST_DIR"), ...)` or
//! `Path::new(env!("CARGO_MANIFEST_DIR")).join(...)` is covered by
//! `scripts/check --inputs`.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

#[derive(Debug, PartialEq, Eq)]
struct ScanResult {
    /// Repo-relative paths resolved from Rust file reads, mapped to the source files naming them.
    paths: BTreeMap<String, Vec<String>>,
    /// Non-literal include or manifest-dir concat invocations that could hide an excluded file.
    opaque: Vec<String>,
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("tools/ sits directly under the repository root")
        .to_path_buf()
}

fn manifest_dir_for(repo_rel_file: &str) -> &'static Path {
    if repo_rel_file.starts_with("tools/") {
        Path::new("tools")
    } else {
        Path::new("")
    }
}

fn normalize_repo_path(base: &Path, rel: &str) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    let joined = if base.as_os_str().is_empty() {
        PathBuf::from(rel)
    } else {
        base.join(rel)
    };
    for comp in joined.components() {
        match comp {
            Component::CurDir => {}
            Component::Normal(s) => parts.push(s.to_str()?.to_owned()),
            Component::ParentDir => {
                parts.pop()?;
            }
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("/"))
    }
}

fn parse_lit_str(tree: &TokenTree) -> Option<String> {
    let TokenTree::Literal(lit) = tree else {
        return None;
    };
    syn::parse_str::<syn::LitStr>(&lit.to_string())
        .ok()
        .map(|s| s.value())
}

fn split_comma_args(stream: TokenStream) -> Vec<Vec<TokenTree>> {
    let mut args = Vec::new();
    let mut cur = Vec::new();
    for tt in stream {
        if let TokenTree::Punct(p) = &tt
            && p.as_char() == ','
        {
            args.push(std::mem::take(&mut cur));
        } else {
            cur.push(tt);
        }
    }
    if !cur.is_empty() {
        args.push(cur);
    }
    args
}

/// Returns true when `tokens` is `env!("CARGO_MANIFEST_DIR")` (with optional `std::`/`core::` prefix).
fn is_env_manifest_dir(tokens: &[TokenTree]) -> bool {
    let n = tokens.len();
    if n < 3 {
        return false;
    }
    let prefix = &tokens[..n - 3];
    let valid_prefix = prefix.is_empty()
        || (prefix.len() == 3
            && matches!(&prefix[0], TokenTree::Ident(id) if id == "std" || id == "core")
            && matches!(&prefix[1], TokenTree::Punct(p) if p.as_char() == ':')
            && matches!(&prefix[2], TokenTree::Punct(p) if p.as_char() == ':'));
    if !valid_prefix {
        return false;
    }
    let TokenTree::Ident(name) = &tokens[n - 3] else {
        return false;
    };
    let TokenTree::Punct(bang) = &tokens[n - 2] else {
        return false;
    };
    let TokenTree::Group(group) = &tokens[n - 1] else {
        return false;
    };
    if name != "env" || bang.as_char() != '!' {
        return false;
    }
    let args = split_comma_args(group.stream());
    args.len() == 1
        && args[0].len() == 1
        && parse_lit_str(&args[0][0]).as_deref() == Some("CARGO_MANIFEST_DIR")
}

enum ConcatValue {
    ManifestRel(String),
    Plain(String),
    Opaque,
}

fn eval_concat(group_stream: TokenStream) -> ConcatValue {
    let args = split_comma_args(group_stream);
    if args.is_empty() {
        return ConcatValue::Opaque;
    }
    let mut manifest_anchored = false;
    let mut buf = String::new();
    for (idx, arg) in args.iter().enumerate() {
        if is_env_manifest_dir(arg) {
            if idx == 0 {
                manifest_anchored = true;
                continue;
            }
            return ConcatValue::Opaque;
        }
        if arg.len() == 1
            && let Some(s) = parse_lit_str(&arg[0])
        {
            buf.push_str(&s);
            continue;
        }
        return ConcatValue::Opaque;
    }
    if manifest_anchored {
        ConcatValue::ManifestRel(buf)
    } else {
        ConcatValue::Plain(buf)
    }
}

/// Checks if `trees[start..]` starts with `Path::new(env!("CARGO_MANIFEST_DIR"))` or
/// `PathBuf::from(env!("CARGO_MANIFEST_DIR"))` (with optional `std::path::` prefix),
/// returning the index immediately after the closing paren group.
fn match_manifest_path_ctor(trees: &[TokenTree], start: usize) -> Option<usize> {
    let mut i = start;
    // Skip optional path segments like `std::path::` or `::std::path::`.
    if matches!(trees.get(i), Some(TokenTree::Punct(p)) if p.as_char() == ':')
        && matches!(trees.get(i + 1), Some(TokenTree::Punct(p)) if p.as_char() == ':')
    {
        i += 2;
    }
    while let (
        Some(TokenTree::Ident(seg)),
        Some(TokenTree::Punct(c1)),
        Some(TokenTree::Punct(c2)),
    ) = (trees.get(i), trees.get(i + 1), trees.get(i + 2))
    {
        if c1.as_char() != ':' || c2.as_char() != ':' {
            break;
        }
        let s = seg.to_string();
        if s == "Path" || s == "PathBuf" {
            let method = match trees.get(i + 3) {
                Some(TokenTree::Ident(m)) => m.to_string(),
                _ => return None,
            };
            if (s == "Path" && method != "new") || (s == "PathBuf" && method != "from") {
                return None;
            }
            let Some(TokenTree::Group(group)) = trees.get(i + 4) else {
                return None;
            };
            if group.delimiter() != Delimiter::Parenthesis {
                return None;
            }
            let inner: Vec<TokenTree> = group.stream().into_iter().collect();
            if is_env_manifest_dir(&inner) {
                return Some(i + 5);
            }
            return None;
        }
        if s == "std" || s == "path" {
            i += 3;
            continue;
        }
        break;
    }
    None
}

/// Consumes any chained `.join("...")` calls starting at `trees[start..]`.
fn collect_chained_joins(trees: &[TokenTree], mut i: usize) -> Option<String> {
    let mut parts = Vec::new();
    while let (
        Some(TokenTree::Punct(dot)),
        Some(TokenTree::Ident(method)),
        Some(TokenTree::Group(group)),
    ) = (trees.get(i), trees.get(i + 1), trees.get(i + 2))
    {
        if dot.as_char() != '.' || method != "join" || group.delimiter() != Delimiter::Parenthesis {
            break;
        }
        let args = split_comma_args(group.stream());
        if args.len() == 1
            && args[0].len() == 1
            && let Some(lit) = parse_lit_str(&args[0][0])
        {
            parts.push(lit);
            i += 3;
        } else {
            break;
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("/"))
    }
}

/// Checks if `trees[i..]` starts with `let [mut] <var> [: Type] = Path::new(env!("CARGO_MANIFEST_DIR"))`,
/// returning `<var>` when matched.
fn match_manifest_let_binding(trees: &[TokenTree], i: usize) -> Option<String> {
    let TokenTree::Ident(kw) = trees.get(i)? else {
        return None;
    };
    if kw != "let" {
        return None;
    }
    let mut j = i + 1;
    if matches!(trees.get(j), Some(TokenTree::Ident(m)) if m == "mut") {
        j += 1;
    }
    let TokenTree::Ident(var) = trees.get(j)? else {
        return None;
    };
    let mut k = j + 1;
    while let Some(tt) = trees.get(k) {
        if let TokenTree::Punct(p) = tt
            && p.as_char() == '='
        {
            k += 1;
            break;
        }
        if let TokenTree::Punct(p) = tt
            && p.as_char() == ';'
        {
            return None;
        }
        k += 1;
    }
    match_manifest_path_ctor(trees, k).map(|_| var.to_string())
}

fn scan_tokens(
    repo_rel_file: &str,
    tokens: TokenStream,
    inherited_bindings: &BTreeSet<String>,
    out: &mut ScanResult,
) {
    let file_dir = Path::new(repo_rel_file).parent().unwrap_or(Path::new(""));
    let manifest_dir = manifest_dir_for(repo_rel_file);
    let trees: Vec<TokenTree> = tokens.into_iter().collect();
    let mut bindings = inherited_bindings.clone();
    let mut i = 0;
    while i < trees.len() {
        // Track lexical `let root = Path::new(env!("CARGO_MANIFEST_DIR"))` bindings within this block.
        if let Some(var) = match_manifest_let_binding(&trees, i) {
            bindings.insert(var);
        }

        // 1. include_str! / include_bytes! / include!
        if let TokenTree::Ident(name) = &trees[i]
            && matches!(
                name.to_string().as_str(),
                "include_str" | "include_bytes" | "include"
            )
            && let (Some(TokenTree::Punct(bang)), Some(TokenTree::Group(group))) =
                (trees.get(i + 1), trees.get(i + 2))
            && bang.as_char() == '!'
        {
            let args = split_comma_args(group.stream());
            let resolved = if args.len() == 1 && args[0].len() == 1 {
                parse_lit_str(&args[0][0]).and_then(|s| normalize_repo_path(file_dir, &s))
            } else if args.len() == 1
                && args[0].len() == 3
                && matches!(&args[0][0], TokenTree::Ident(c) if c == "concat")
                && matches!(&args[0][1], TokenTree::Punct(p) if p.as_char() == '!')
                && let TokenTree::Group(cg) = &args[0][2]
            {
                match eval_concat(cg.stream()) {
                    ConcatValue::ManifestRel(s) => {
                        normalize_repo_path(manifest_dir, s.trim_start_matches('/'))
                    }
                    ConcatValue::Plain(s) => normalize_repo_path(file_dir, &s),
                    ConcatValue::Opaque => None,
                }
            } else {
                None
            };
            match resolved {
                Some(path) => out
                    .paths
                    .entry(path)
                    .or_default()
                    .push(repo_rel_file.to_owned()),
                None => out.opaque.push(format!(
                    "{repo_rel_file}: non-literal {name}!({})",
                    group.stream()
                )),
            }
            i += 3;
            continue;
        }

        // 2. Standalone concat!(env!("CARGO_MANIFEST_DIR"), "/...")
        if let TokenTree::Ident(name) = &trees[i]
            && name == "concat"
            && let (Some(TokenTree::Punct(bang)), Some(TokenTree::Group(group))) =
                (trees.get(i + 1), trees.get(i + 2))
            && bang.as_char() == '!'
        {
            let args = split_comma_args(group.stream());
            if args.iter().any(|a| is_env_manifest_dir(a)) {
                match eval_concat(group.stream()) {
                    ConcatValue::ManifestRel(s) => {
                        let trimmed = s.trim_start_matches('/');
                        match normalize_repo_path(manifest_dir, trimmed) {
                            Some(path) => out
                                .paths
                                .entry(path)
                                .or_default()
                                .push(repo_rel_file.to_owned()),
                            None => out.opaque.push(format!(
                                "{repo_rel_file}: invalid CARGO_MANIFEST_DIR concat path `{s}`"
                            )),
                        }
                    }
                    _ => out.opaque.push(format!(
                        "{repo_rel_file}: non-literal concat!(env!(\"CARGO_MANIFEST_DIR\"), ...)"
                    )),
                }
                i += 3;
                continue;
            }
        }

        // 3. Direct Path::new(env!("CARGO_MANIFEST_DIR")).join("...")
        if let Some(after) = match_manifest_path_ctor(&trees, i)
            && let Some(joined) = collect_chained_joins(&trees, after)
            && let Some(path) = normalize_repo_path(manifest_dir, joined.trim_start_matches('/'))
        {
            out.paths
                .entry(path)
                .or_default()
                .push(repo_rel_file.to_owned());
        }

        // 4. Bound variable `<var>.join("...")` where `<var>` holds `Path::new(env!("CARGO_MANIFEST_DIR"))`
        if let TokenTree::Ident(var) = &trees[i]
            && bindings.contains(&var.to_string())
            && let Some(joined) = collect_chained_joins(&trees, i + 1)
            && let Some(path) = normalize_repo_path(manifest_dir, joined.trim_start_matches('/'))
        {
            out.paths
                .entry(path)
                .or_default()
                .push(repo_rel_file.to_owned());
        }

        if let TokenTree::Group(g) = &trees[i] {
            scan_tokens(repo_rel_file, g.stream(), &bindings, out);
        }
        i += 1;
    }
}

fn scan_rust_source(repo_rel_file: &str, source: &str) -> ScanResult {
    let tokens: TokenStream = source
        .parse()
        .unwrap_or_else(|e| panic!("lexing {repo_rel_file}: {e}"));
    let bindings = BTreeSet::new();
    let mut out = ScanResult {
        paths: BTreeMap::new(),
        opaque: Vec::new(),
    };
    scan_tokens(repo_rel_file, tokens, &bindings, &mut out);
    out
}

fn collect_rs_files(root: &Path, dir: &Path, out: &mut Vec<String>) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("reading {}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect_rs_files(root, &path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let rel = path
                .strip_prefix(root)
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned();
            out.push(rel);
        }
    }
}

/// Checks each path against the real `scripts/check --inputs` in an isolated temporary Git
/// repository: modifying a covered file makes `--inputs` fail; modifying an excluded file
/// leaves `--inputs` succeeding. Returns every path that `scripts/check` did NOT cover.
fn find_uncovered_paths(check_script: &Path, paths: &[String]) -> Vec<String> {
    if paths.is_empty() {
        return Vec::new();
    }
    let tmp = tempfile::tempdir().unwrap();
    let fixture = tmp.path().join("repo");
    let bin = tmp.path().join("bin");
    fs::create_dir_all(fixture.join("scripts")).unwrap();
    fs::create_dir_all(&bin).unwrap();
    fs::copy(check_script, fixture.join("scripts/check")).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let rustc = bin.join("rustc");
        let cargo = bin.join("cargo");
        fs::write(&rustc, "#!/usr/bin/env bash\necho 'rustc 1.100.0'\n").unwrap();
        fs::write(&cargo, "#!/usr/bin/env bash\necho 'cargo 1.100.0'\n").unwrap();
        fs::set_permissions(&rustc, fs::Permissions::from_mode(0o755)).unwrap();
        fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).unwrap();
        fs::set_permissions(
            fixture.join("scripts/check"),
            fs::Permissions::from_mode(0o755),
        )
        .unwrap();
    }

    let git = |args: &[&str]| {
        let status = Command::new("git")
            .arg("-C")
            .arg(&fixture)
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?} failed");
    };
    git(&["init", "--quiet", "--template="]);
    for rel in paths {
        let full = fixture.join(rel);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&full, "base\n").unwrap();
    }
    git(&["add", "--", "."]);
    git(&[
        "-c",
        "user.name=Checks",
        "-c",
        "user.email=checks@example.invalid",
        "-c",
        "core.hooksPath=/dev/null",
        "commit",
        "--quiet",
        "--no-gpg-sign",
        "-m",
        "probe",
    ]);

    let path_env = format!("{}:/usr/bin:/bin", bin.display());
    let run_inputs = || {
        Command::new(fixture.join("scripts/check"))
            .arg("--inputs")
            .env("PATH", &path_env)
            .env_remove("RUSTC")
            .env_remove("RUSTFLAGS")
            .env_remove("CARGO_ENCODED_RUSTFLAGS")
            .env_remove("RUSTDOCFLAGS")
            .env_remove("RUSTUP_TOOLCHAIN")
            .output()
            .unwrap()
    };

    let clean = run_inputs();
    assert!(
        clean.status.success(),
        "clean fixture --inputs failed: {}",
        String::from_utf8_lossy(&clean.stderr)
    );

    let mut uncovered = Vec::new();
    for rel in paths {
        let full = fixture.join(rel);
        fs::write(&full, "mutated\n").unwrap();
        let res = run_inputs();
        if res.status.success() {
            uncovered.push(rel.clone());
        }
        fs::write(&full, "base\n").unwrap();
    }
    uncovered
}

#[test]
fn every_rust_file_read_is_covered_by_scripts_check_inputs() {
    let root = repo_root();
    let mut rs_files = Vec::new();
    for dir in ["src", "tests", "tools/src"] {
        collect_rs_files(&root, &root.join(dir), &mut rs_files);
    }
    assert!(!rs_files.is_empty(), "expected Rust source files");

    let mut all_paths: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut all_opaque = Vec::new();
    for rel in &rs_files {
        let source = fs::read_to_string(root.join(rel)).unwrap();
        let scan = scan_rust_source(rel, &source);
        for (p, callers) in scan.paths {
            all_paths.entry(p).or_default().extend(callers);
        }
        all_opaque.extend(scan.opaque);
    }
    assert!(
        all_opaque.is_empty(),
        "non-literal include or CARGO_MANIFEST_DIR concat cannot be verified against check inputs:\n{}",
        all_opaque.join("\n")
    );

    // Expand any resolved directory (such as `src/game`) into its tracked files.
    let mut probe_files: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (p, callers) in all_paths {
        let abs = root.join(&p);
        if abs.is_dir() {
            let output = Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(["ls-files", "--", &p])
                .output()
                .unwrap();
            assert!(output.status.success(), "git ls-files {p} failed");
            let listed = String::from_utf8(output.stdout).unwrap();
            assert!(
                !listed.trim().is_empty(),
                "directory {p} referenced by {callers:?} contains no tracked files"
            );
            for file in listed.lines() {
                probe_files
                    .entry(file.to_owned())
                    .or_default()
                    .extend(callers.iter().cloned());
            }
        } else {
            probe_files.entry(p).or_default().extend(callers);
        }
    }

    // Confirm known covered docs were actually discovered (guard against empty/blind scanner).
    for expected in [
        "README.md",
        "docs/player-instructions.md",
        "docs/agents/saves.md",
        "docs/agents/seat.md",
        "scripts/play",
    ] {
        assert!(
            probe_files.contains_key(expected),
            "drift guard scanner missed expected covered file `{expected}`"
        );
    }

    let unique: Vec<String> = probe_files.keys().cloned().collect();
    let uncovered = find_uncovered_paths(&root.join("scripts/check"), &unique);
    assert!(
        uncovered.is_empty(),
        "Rust code reads file(s) excluded from `scripts/check --inputs`:\n{}",
        uncovered
            .iter()
            .map(|p| format!("  {p} (referenced by {:?})", probe_files[p]))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn drift_guard_catches_excluded_reads_and_ignores_comments_and_strings() {
    let synthetic = r##"
        // include_str!("../docs/playing.md")
        /* concat!(env!("CARGO_MANIFEST_DIR"), "/GLOSSARY.md") */
        const FAKE: &str = r#"include_str!("../docs/playing.md")"#;
        const A: &str = include_str!("../docs/playing.md");
        const B: &[u8] = include_bytes!("../.claude/hooks/heavy-cargo.sh");
        fn read_docs() {
            let _ = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/GLOSSARY.md"));
            let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
            let _ = root.join(".githooks/commit-msg");
            let _ = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("LICENSE");
        }
        fn unrelated_tempdir_root() {
            let root = tempdir();
            let _ = root.join("CLAUDE.md");
        }
    "##;
    let scan = scan_rust_source("src/example.rs", synthetic);
    assert!(
        scan.opaque.is_empty(),
        "unexpected opaque: {:?}",
        scan.opaque
    );
    let found: Vec<String> = scan.paths.keys().cloned().collect();
    assert_eq!(
        found,
        vec![
            ".claude/hooks/heavy-cargo.sh",
            ".githooks/commit-msg",
            "GLOSSARY.md",
            "LICENSE",
            "docs/playing.md",
        ]
    );

    let uncovered = find_uncovered_paths(&repo_root().join("scripts/check"), &found);
    assert_eq!(
        uncovered, found,
        "every synthetic excluded read must be reported uncovered by scripts/check --inputs"
    );

    let opaque = scan_rust_source("src/opaque.rs", "const X: &str = include_str!(other!());");
    assert_eq!(opaque.opaque.len(), 1);
}
